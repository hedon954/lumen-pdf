use crate::application::note::use_case::NoteUseCase;
use crate::application::pdf_document::use_case::PdfDocumentUseCase;
use crate::application::shelf::use_case::ShelfUseCase;
use crate::application::translation::use_case::TranslationUseCase;
use crate::application::update::AppUpdateUseCase;
use crate::application::vocabulary::use_case::VocabularyUseCase;
use crate::domain::note::entity::{NoteEntry, SaveNoteRequest, UpdateNoteRequest};
use crate::domain::pdf_document::entity::{ImportedPdf, PdfDocument, UpsertPdfRequest};
use crate::domain::shelf::entity::{DeletionPreview, Shelf, ShelfPage, ShelfPlacement};
use crate::domain::translation::entity::{
    ImageAttachment, ImageInputCapability, TranslationRequest, TranslationResult,
};
use crate::domain::translation::repository::StreamProgress;
use crate::domain::update::{AppUpdateFailure, AppUpdateStatus, UpdateDownloadError};
use crate::domain::vocabulary::entity::{
    SaveVocabularyRequest, UpdateVocabularyRequest, VocabularyEntry,
};
use crate::error::LumenError;
use crate::infrastructure::db::{self, DbPool};
use crate::infrastructure::db::{
    note_repo::SqliteNoteRepo, pdf_document_repo::SqlitePdfDocumentRepo,
    shelf_repo::SqliteShelfRepo, translation_cache_repo::SqliteTranslationCacheRepo,
    vocabulary_repo::SqliteVocabularyRepo,
};
use crate::infrastructure::library_store::LibraryStore;
use crate::infrastructure::translator::{
    dictionary_phonetic::DictionaryApiPhoneticProvider,
    fallback_translator::FallbackTranslator,
    llm_translator::{LlmConfig, LlmTranslator},
};
use crate::infrastructure::update::GithubReleaseFeed;
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock, RwLock};

// ── Global state ────────────────────────────────────────────────────────────

static POOL: OnceLock<DbPool> = OnceLock::new();
/// 书库目录：`data.db` 同目录下的 `Library/`。
static LIBRARY_ROOT: OnceLock<PathBuf> = OnceLock::new();
/// 这次启动的书库迁移结果，供 Swift 写进日志。
static LIBRARY_MIGRATION: OnceLock<LibraryMigrationSummary> = OnceLock::new();

/// 书库迁移的计数：复制了几本、几本找不到原文件、几本复制失败；整体出错时带上原因。
#[derive(Debug, Clone, uniffi::Record)]
pub struct LibraryMigrationSummary {
    pub copied: u32,
    pub missing: u32,
    pub failed: u32,
    pub error: Option<String>,
}

/// `initialize` 之后调用；还没初始化时为空。
#[uniffi::export]
pub fn library_migration_summary() -> Option<LibraryMigrationSummary> {
    LIBRARY_MIGRATION.get().cloned()
}
// RwLock so the config can be hot-swapped without restarting the app.
static LLM_CONFIG: RwLock<Option<LlmConfig>> = RwLock::new(None);

/// Called once on app launch. Safe to call again — the DB pool is only created
/// once; calling again only updates the LLM config (useful for re-init after
/// settings change, though `update_llm_config` is preferred for that).
#[uniffi::export]
pub fn initialize(db_path: String, config: AppConfig) -> Result<(), LumenError> {
    // Pool: only create if not already initialised.
    if POOL.get().is_none() {
        let pool = db::create_pool(&db_path).map_err(|e| LumenError::DatabaseError {
            message: e.to_string(),
        })?;
        {
            let conn = pool.get().map_err(|e| LumenError::DatabaseError {
                message: e.to_string(),
            })?;
            crate::infrastructure::db::migration::run(&conn)?;
            let store = LibraryStore::for_database(Path::new(&db_path));
            // 把还没复制进书库的书复制进去。失败时这些书照旧用原路径，下次启动再试。
            let summary = match crate::infrastructure::db::library::migrate(
                &conn,
                &store,
                Path::new(&db_path),
            ) {
                Ok(report) => LibraryMigrationSummary {
                    copied: report.copied as u32,
                    missing: report.missing as u32,
                    failed: report.failed as u32,
                    error: None,
                },
                Err(error) => LibraryMigrationSummary {
                    copied: 0,
                    missing: 0,
                    failed: 0,
                    error: Some(error.to_string()),
                },
            };
            let _ = LIBRARY_MIGRATION.set(summary);
            let _ = LIBRARY_ROOT.set(store.root().to_path_buf());
        }
        // Ignore error if another thread beat us to it.
        let _ = POOL.set(pool);
        // 阅读日志写不了不影响阅读，忽略错误。
        let _ = super::reading_log_api::start_reading_log(&db_path);
    }

    // Config: always write (allows subsequent calls to update settings).
    set_llm_config_inner(config)?;
    Ok(())
}

/// Hot-swap the LLM configuration without touching the DB pool.
/// Call this when the user saves new settings in the UI — takes effect
/// immediately for the next translation request.
#[uniffi::export]
pub fn update_llm_config(config: AppConfig) -> Result<(), LumenError> {
    set_llm_config_inner(config)
}

fn set_llm_config_inner(config: AppConfig) -> Result<(), LumenError> {
    let mut guard = LLM_CONFIG.write().map_err(|_| LumenError::DatabaseError {
        message: "LLM config lock poisoned".into(),
    })?;
    *guard = Some(LlmConfig {
        base_url: config.llm_base_url,
        api_key: config.llm_api_key,
        model: config.llm_model,
        target_language: config.target_language,
        word_prompt_template: config.word_prompt_template,
        sentence_prompt_template: config.sentence_prompt_template,
        explanation_prompt_template: config.explanation_prompt_template,
        word_system_prompt: config.word_system_prompt,
        sentence_system_prompt: config.sentence_system_prompt,
        explanation_system_prompt: config.explanation_system_prompt,
        extra_config: config.llm_extra_config,
    });
    Ok(())
}

fn pool() -> Result<&'static DbPool, LumenError> {
    POOL.get().ok_or(LumenError::ConfigNotInitialized)
}

/// Returns a *clone* of the current LLM config (cheap — all fields are `String`).
fn llm_config() -> Result<LlmConfig, LumenError> {
    LLM_CONFIG
        .read()
        .map_err(|_| LumenError::ConfigNotInitialized)?
        .clone()
        .ok_or(LumenError::ConfigNotInitialized)
}

fn translation_use_case(config: &LlmConfig) -> Result<TranslationUseCase, LumenError> {
    let pool = pool()?;
    let cache = Arc::new(SqliteTranslationCacheRepo::new(pool.clone()));
    let llm = Arc::new(LlmTranslator::new(config.clone()));
    let fallback = Arc::new(FallbackTranslator::new(config.target_language.clone()));
    let phonetic = Arc::new(DictionaryApiPhoneticProvider::new());

    Ok(TranslationUseCase::with_phonetic_for_language(
        cache,
        llm,
        fallback,
        phonetic,
        config.word_cache_scope(),
    ))
}

fn llm_translator() -> Result<LlmTranslator, LumenError> {
    Ok(LlmTranslator::new(llm_config()?))
}

fn stream_progress(callback: Arc<dyn TranslationStreamCallback>) -> StreamProgress {
    Box::new(move |partial| callback.on_progress(partial))
}

fn vocabulary_use_case() -> Result<VocabularyUseCase, LumenError> {
    Ok(VocabularyUseCase::new(Arc::new(SqliteVocabularyRepo::new(
        pool()?.clone(),
    ))))
}

fn pdf_document_use_case() -> Result<PdfDocumentUseCase, LumenError> {
    let root = LIBRARY_ROOT.get().ok_or(LumenError::ConfigNotInitialized)?;
    Ok(PdfDocumentUseCase::new(Arc::new(
        SqlitePdfDocumentRepo::new(pool()?.clone(), LibraryStore::new(root.clone())),
    )))
}

fn shelf_use_case() -> Result<ShelfUseCase, LumenError> {
    let root = LIBRARY_ROOT.get().ok_or(LumenError::ConfigNotInitialized)?;
    Ok(ShelfUseCase::new(Arc::new(SqliteShelfRepo::new(
        pool()?.clone(),
        LibraryStore::new(root.clone()),
    ))))
}

fn note_use_case() -> Result<NoteUseCase, LumenError> {
    Ok(NoteUseCase::new(Arc::new(SqliteNoteRepo::new(
        pool()?.clone(),
    ))))
}

// ── Config type ─────────────────────────────────────────────────────────────

#[derive(Debug, Clone, uniffi::Record)]
pub struct AppConfig {
    pub llm_base_url: String,
    pub llm_api_key: String,
    pub llm_model: String,
    pub target_language: String,
    pub word_prompt_template: String,
    pub sentence_prompt_template: String,
    pub explanation_prompt_template: String,
    pub word_system_prompt: String,
    pub sentence_system_prompt: String,
    pub explanation_system_prompt: String,
    pub llm_extra_config: String,
}

/// Provider Extra Config used when Settings leaves the field empty.
/// Pure host/model heuristics; does not require `initialize`.
#[uniffi::export]
pub fn default_extra_config(base_url: String, model: String) -> String {
    crate::infrastructure::translator::thinking_control::default_extra_config_json(
        &base_url, &model,
    )
}

// ── Translation API ──────────────────────────────────────────────────────────

/// Foreign-implemented callback used by streaming translation APIs to publish
/// partial `TranslationResult`s as soon as individual JSON fields finish
/// streaming from the LLM. Called many times per request, finally with the
/// fully-populated result. Implementations should marshal to the UI thread
/// and update the bubble; do not block.
#[uniffi::export(with_foreign)]
pub trait TranslationStreamCallback: Send + Sync {
    fn on_progress(&self, partial: TranslationResult);
}

/// Streaming word-level translation. Returns the same final `TranslationResult`
/// as a blocking lookup, but invokes `callback.on_progress` repeatedly while the
/// response streams in. Cache hits emit exactly once unless `skip_cache` is
/// true, which forces a fresh LLM call so the user can regenerate an
/// unsatisfactory explanation.
#[uniffi::export(async_runtime = "tokio")]
pub async fn translate_streaming(
    request: TranslationRequest,
    callback: Arc<dyn TranslationStreamCallback>,
    skip_cache: bool,
) -> Result<TranslationResult, LumenError> {
    let config = llm_config()?;
    translation_use_case(&config)?
        .translate_streaming(request, stream_progress(callback), skip_cache)
        .await
}

/// Streaming sentence translation. The callback fires repeatedly with partial
/// `TranslationResult`s containing the in-progress `context_sentence_translation`,
/// then a final emit with `sentence_breakdown` filled in (for long / complex
/// sentences). Short / simple sentences come back with an empty breakdown.
#[uniffi::export(async_runtime = "tokio")]
pub async fn translate_sentence_streaming(
    sentence: String,
    callback: Arc<dyn TranslationStreamCallback>,
) -> Result<TranslationResult, LumenError> {
    llm_translator()?
        .translate_sentence_streaming(&sentence, stream_progress(callback))
        .await
}

/// Streaming explanation for selected text. The LLM receives the selection and
/// its surrounding context, then streams an explanation into
/// `context_explanation` so the Swift UI can display it immediately and save
/// it as a note.
#[uniffi::export(async_runtime = "tokio")]
pub async fn explain_selection_streaming(
    selection: String,
    context: String,
    focus: String,
    images: Vec<ImageAttachment>,
    callback: Arc<dyn TranslationStreamCallback>,
) -> Result<TranslationResult, LumenError> {
    llm_translator()?
        .explain_selection_streaming(
            &selection,
            &context,
            &focus,
            &images,
            stream_progress(callback),
        )
        .await
}

/// Detect whether the configured model accepts image input. Providers that
/// expose model modality metadata are checked first; otherwise the translator
/// sends one minimal image probe. Authentication, network, and rate-limit
/// failures return `Unknown` rather than being misclassified as unsupported.
#[uniffi::export(async_runtime = "tokio")]
pub async fn detect_image_input_capability() -> Result<ImageInputCapability, LumenError> {
    Ok(llm_translator()?.detect_image_input_capability().await)
}

// ── Vocabulary API ───────────────────────────────────────────────────────────

#[uniffi::export]
pub fn save_vocabulary(req: SaveVocabularyRequest) -> Result<VocabularyEntry, LumenError> {
    vocabulary_use_case()?.save(req)
}

#[uniffi::export]
pub fn get_vocabulary_by_word_and_hash(
    word: String,
    sentence_hash: String,
) -> Result<Option<VocabularyEntry>, LumenError> {
    vocabulary_use_case()?.get_by_word_and_hash(&word, &sentence_hash)
}

#[uniffi::export]
pub fn list_vocabulary() -> Result<Vec<VocabularyEntry>, LumenError> {
    vocabulary_use_case()?.list()
}

#[uniffi::export]
pub fn delete_vocabulary(id: String) -> Result<(), LumenError> {
    vocabulary_use_case()?.delete(&id)
}

#[uniffi::export]
pub fn update_vocabulary_annotation(id: String, annotation_id: String) -> Result<(), LumenError> {
    vocabulary_use_case()?.update_annotation_id(&id, &annotation_id)
}

#[uniffi::export]
pub fn increment_vocabulary_query_count(id: String) -> Result<(), LumenError> {
    vocabulary_use_case()?.increment_query_count(&id)
}

#[uniffi::export]
pub fn update_vocabulary(req: UpdateVocabularyRequest) -> Result<VocabularyEntry, LumenError> {
    vocabulary_use_case()?.update(req)
}

// ── PDF Document API ─────────────────────────────────────────────────────────

#[uniffi::export]
pub fn upsert_pdf_document(req: UpsertPdfRequest) -> Result<PdfDocument, LumenError> {
    pdf_document_use_case()?.upsert(req)
}

/// 导入原文件：复制进书库，或复用路径 / 内容相同的已有书。原文件不会被修改或移动。
#[uniffi::export]
pub fn import_pdf_document(req: UpsertPdfRequest) -> Result<ImportedPdf, LumenError> {
    pdf_document_use_case()?.import(req)
}

#[uniffi::export]
pub fn save_reading_position(
    file_path: String,
    page: u32,
    scroll_offset: f64,
) -> Result<(), LumenError> {
    pdf_document_use_case()?.save_reading_position(&file_path, page, scroll_offset)
}

#[uniffi::export]
pub fn list_pdf_documents() -> Result<Vec<PdfDocument>, LumenError> {
    pdf_document_use_case()?.list()
}

#[uniffi::export]
pub fn delete_pdf_document(file_path: String) -> Result<(), LumenError> {
    pdf_document_use_case()?.delete(&file_path)
}

#[uniffi::export]
pub fn list_shelf(parent_id: Option<String>) -> Result<ShelfPage, LumenError> {
    shelf_use_case()?.page(parent_id.as_deref())
}

#[uniffi::export]
pub fn create_shelf(parent_id: Option<String>, name: String) -> Result<Shelf, LumenError> {
    shelf_use_case()?.create(parent_id.as_deref(), &name)
}

#[uniffi::export]
pub fn rename_shelf(id: String, name: String) -> Result<Shelf, LumenError> {
    shelf_use_case()?.rename(&id, &name)
}

#[uniffi::export]
pub fn move_shelf(id: String, parent_id: Option<String>) -> Result<(), LumenError> {
    shelf_use_case()?.move_shelf(&id, parent_id.as_deref())
}

#[uniffi::export]
pub fn move_document(id: String, parent_id: Option<String>) -> Result<(), LumenError> {
    shelf_use_case()?.move_document(&id, parent_id.as_deref())
}

#[uniffi::export]
pub fn reorder_shelf(
    parent_id: Option<String>,
    order: Vec<ShelfPlacement>,
) -> Result<(), LumenError> {
    shelf_use_case()?.reorder(parent_id.as_deref(), &order)
}

#[uniffi::export]
pub fn place_document(id: String, parent_id: Option<String>) -> Result<(), LumenError> {
    shelf_use_case()?.place_document(&id, parent_id.as_deref())
}

#[uniffi::export]
pub fn preview_document_deletion(ids: Vec<String>) -> Result<DeletionPreview, LumenError> {
    shelf_use_case()?.preview_documents(&ids)
}

#[uniffi::export]
pub fn preview_shelf_deletion(id: String) -> Result<DeletionPreview, LumenError> {
    shelf_use_case()?.preview_shelf(&id)
}

#[uniffi::export]
pub fn preview_library_deletion() -> Result<DeletionPreview, LumenError> {
    shelf_use_case()?.preview_library()
}

#[uniffi::export]
pub fn delete_documents(ids: Vec<String>) -> Result<(), LumenError> {
    shelf_use_case()?.delete_documents(&ids)
}

#[uniffi::export]
pub fn delete_shelf(id: String) -> Result<(), LumenError> {
    shelf_use_case()?.delete_shelf(&id)
}

#[uniffi::export]
pub fn delete_library() -> Result<(), LumenError> {
    shelf_use_case()?.delete_library()
}

#[uniffi::export]
pub fn delete_shelf_if_empty(id: String) -> Result<(), LumenError> {
    shelf_use_case()?.delete_if_empty(&id)
}

// ── Note API ───────────────────────────────────────────────────────────────

#[uniffi::export]
pub fn save_note(req: SaveNoteRequest) -> Result<NoteEntry, LumenError> {
    note_use_case()?.save(req)
}

#[uniffi::export]
pub fn apply_note_history_snapshot(
    remove_ids: Vec<String>,
    restore_notes: Vec<NoteEntry>,
) -> Result<(), LumenError> {
    note_use_case()?.apply_history_snapshot(remove_ids, restore_notes)
}

#[uniffi::export]
pub fn list_notes() -> Result<Vec<NoteEntry>, LumenError> {
    note_use_case()?.list()
}

#[uniffi::export]
pub fn list_notes_by_pdf(pdf_path: String) -> Result<Vec<NoteEntry>, LumenError> {
    note_use_case()?.list_by_pdf(&pdf_path)
}

#[uniffi::export]
pub fn delete_note(id: String) -> Result<(), LumenError> {
    note_use_case()?.delete(&id)
}

#[uniffi::export]
pub fn update_note(req: UpdateNoteRequest) -> Result<NoteEntry, LumenError> {
    note_use_case()?.update(req)
}

/// Whether a download URL or redirect may be followed while installing an update.
/// Does not require `initialize`.
#[uniffi::export]
pub fn is_trusted_update_url(url: String) -> bool {
    crate::domain::update::is_trusted_update_url(&url)
}

/// Whether `url` is the official GitHub release asset for `file_name`.
#[uniffi::export]
pub fn is_official_release_asset_url(url: String, file_name: String) -> bool {
    crate::domain::update::is_official_release_asset_url(&url, &file_name)
}

/// Starts a new disk-image download generation. A cancel from the previous
/// attempt does not apply. Does not require `initialize`.
#[uniffi::export]
pub fn begin_app_update_download() {
    crate::infrastructure::update::begin_download();
}

/// Cancels the download generation started by `begin_app_update_download`.
#[uniffi::export]
pub fn cancel_app_update_download() {
    crate::infrastructure::update::cancel_download();
}

/// Progress for the disk-image download. `fraction` is from 0 to 1.
/// Invoked on a background thread; do not block.
#[uniffi::export(with_foreign)]
pub trait UpdateDownloadCallback: Send + Sync {
    fn on_progress(&self, fraction: f64);
}

/// Download an official release disk image to `destination_path`.
/// Uses the same proxy selection as update checks. When a proxy is configured
/// and that attempt fails transport or checksum, retries once directly.
/// Does not require `initialize`.
#[uniffi::export(async_runtime = "tokio")]
pub async fn download_app_update(
    url: String,
    file_name: String,
    destination_path: String,
    expected_bytes: u64,
    expected_sha256: String,
    callback: Arc<dyn UpdateDownloadCallback>,
) -> Result<(), UpdateDownloadError> {
    crate::infrastructure::update::download_release_asset(
        &url,
        &file_name,
        Path::new(&destination_path),
        expected_bytes,
        &expected_sha256,
        move |fraction| callback.on_progress(fraction),
    )
    .await
}

/// Compare the running version with the latest stable GitHub release.
/// Network failures are reported as `AppUpdateStatus::Failed` and do not require `initialize`.
#[uniffi::export(async_runtime = "tokio")]
pub async fn check_app_update(current_version: String) -> AppUpdateStatus {
    let Some(feed) = GithubReleaseFeed::new() else {
        return AppUpdateStatus::Failed {
            reason: AppUpdateFailure::FeedUnavailable,
            detail: String::new(),
        };
    };
    AppUpdateUseCase::new(feed).check(current_version).await
}
