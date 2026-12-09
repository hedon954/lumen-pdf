import SwiftUI

enum NoteAutoSavePolicy {
    static let debounceNanoseconds: UInt64 = 450_000_000

    static func textToSave(_ text: String, lastSaved: String) -> String? {
        let trimmed = text.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmed.isEmpty else { return nil }
        let last = lastSaved.trimmingCharacters(in: .whitespacesAndNewlines)
        guard trimmed != last else { return nil }
        return trimmed
    }
}

struct AutoSavingNoteEditor: View {
    let minLineLimit: Int
    let maxLineLimit: Int
    let focusOnAppear: Bool
    let onResignFocus: (() -> Void)?
    let onSave: (String, String) -> Bool

    @State private var text: String
    @State private var lastSavedText: String
    @State private var didSaveSuccessfully = false
    @State private var saveFailed = false
    @State private var saveTask: Task<Void, Never>?
    @FocusState private var isFocused: Bool

    init(
        initialText: String,
        minLineLimit: Int = 2,
        maxLineLimit: Int = 12,
        focusOnAppear: Bool = false,
        onResignFocus: (() -> Void)? = nil,
        onSave: @escaping (String) -> Bool
    ) {
        self.minLineLimit = minLineLimit
        self.maxLineLimit = maxLineLimit
        self.focusOnAppear = focusOnAppear
        self.onResignFocus = onResignFocus
        self.onSave = { text, _ in onSave(text) }
        _text = State(initialValue: initialText)
        _lastSavedText = State(initialValue: initialText)
    }

    init(
        initialText: String,
        minLineLimit: Int = 2,
        maxLineLimit: Int = 12,
        focusOnAppear: Bool = false,
        onResignFocus: (() -> Void)? = nil,
        onSaveWithPreviousText: @escaping (String, String) -> Bool
    ) {
        self.minLineLimit = minLineLimit
        self.maxLineLimit = maxLineLimit
        self.focusOnAppear = focusOnAppear
        self.onResignFocus = onResignFocus
        self.onSave = onSaveWithPreviousText
        _text = State(initialValue: initialText)
        _lastSavedText = State(initialValue: initialText)
    }

    var body: some View {
        VStack(alignment: .leading, spacing: 6) {
            TextField("输入笔记", text: $text, axis: .vertical)
                .textFieldStyle(.plain)
                .font(.callout)
                .lineLimit(minLineLimit...max(maxLineLimit, 10_000))
                .focused($isFocused)
                .onExitCommand {
                    if onResignFocus != nil {
                        finishEditing()
                    }
                }
                .padding(8)
                .background(.background.opacity(0.72), in: RoundedRectangle(cornerRadius: 8))
                .overlay(
                    RoundedRectangle(cornerRadius: 8)
                        .strokeBorder(Color.primary.opacity(isFocused ? 0.18 : 0.08), lineWidth: 0.5)
                )
                .help("修改后自动保存")

            HStack(spacing: 8) {
                Text("修改后自动保存")
                    .font(.caption2)
                    .foregroundStyle(.tertiary)
                Spacer()
                if saveFailed {
                    Label("保存失败", systemImage: "exclamationmark.triangle.fill")
                        .font(.caption.weight(.medium))
                        .foregroundStyle(.orange)
                } else if didSaveSuccessfully {
                    Label("保存成功", systemImage: "checkmark.circle.fill")
                        .font(.caption.weight(.medium))
                        .foregroundStyle(.green)
                        .padding(.horizontal, 8)
                        .padding(.vertical, 3)
                        .background(.green.opacity(0.12), in: Capsule())
                }
                if onResignFocus != nil {
                    Button("完成", action: finishEditing)
                        .buttonStyle(.bordered)
                        .controlSize(.mini)
                }
            }
        }
        .onChange(of: text) { _, newValue in
            scheduleSave(newValue)
        }
        .onAppear {
            if focusOnAppear {
                isFocused = true
            }
        }
        .onChange(of: isFocused) { _, focused in
            guard !focused else { return }
            finishEditing()
        }
        .onDisappear {
            saveTask?.cancel()
            persistIfNeeded(text)
        }
    }

    private func finishEditing() {
        saveTask?.cancel()
        persistIfNeeded(text)
        isFocused = false
        onResignFocus?()
    }

    private func scheduleSave(_ newValue: String) {
        didSaveSuccessfully = false
        saveFailed = false
        saveTask?.cancel()
        saveTask = Task { @MainActor in
            try? await Task.sleep(nanoseconds: NoteAutoSavePolicy.debounceNanoseconds)
            guard !Task.isCancelled else { return }
            persistIfNeeded(newValue)
        }
    }

    private func persistIfNeeded(_ newValue: String) {
        guard let prepared = NoteAutoSavePolicy.textToSave(newValue, lastSaved: lastSavedText) else {
            return
        }
        if onSave(prepared, lastSavedText) {
            lastSavedText = prepared
            didSaveSuccessfully = true
            saveFailed = false
        } else {
            saveFailed = true
            didSaveSuccessfully = false
        }
    }
}

struct ReadableNoteBody: View {
    let markdown: String
    let minLineLimit: Int
    let rendersMarkdown: Bool
    /// Chat bubbles hug their text. Plain notes keep the full row.
    let sizesToText: Bool
    let onSave: (String, String) -> Bool

    @State private var isEditing = false

    init(
        markdown: String,
        minLineLimit: Int = 2,
        rendersMarkdown: Bool = true,
        sizesToText: Bool = false,
        onSave: @escaping (String) -> Bool
    ) {
        self.markdown = markdown
        self.minLineLimit = minLineLimit
        self.rendersMarkdown = rendersMarkdown
        self.sizesToText = sizesToText
        self.onSave = { text, _ in onSave(text) }
    }

    init(
        markdown: String,
        minLineLimit: Int = 2,
        rendersMarkdown: Bool = true,
        sizesToText: Bool = false,
        onSaveWithPreviousText: @escaping (String, String) -> Bool
    ) {
        self.markdown = markdown
        self.minLineLimit = minLineLimit
        self.rendersMarkdown = rendersMarkdown
        self.sizesToText = sizesToText
        self.onSave = onSaveWithPreviousText
    }

    var body: some View {
        if isEditing {
            AutoSavingNoteEditor(
                initialText: markdown,
                minLineLimit: minLineLimit,
                focusOnAppear: true,
                onResignFocus: { isEditing = false },
                onSaveWithPreviousText: onSave
            )
            .frame(maxWidth: .infinity, alignment: .leading)
        } else {
            Button {
                isEditing = true
            } label: {
                if sizesToText {
                    ViewThatFits(in: .horizontal) {
                        noteText.fixedSize(horizontal: true, vertical: true)
                        noteText
                            .frame(maxWidth: .infinity, alignment: .leading)
                            .fixedSize(horizontal: false, vertical: true)
                    }
                } else {
                    noteText.frame(maxWidth: .infinity, alignment: .leading)
                }
            }
            .buttonStyle(.plain)
        }
    }

    @ViewBuilder
    private var noteText: some View {
        if rendersMarkdown {
            MarkdownText(markdown: markdown, fillsWidth: !sizesToText)
        } else {
            Text(markdown)
                .font(.callout)
                .foregroundStyle(.primary)
                .multilineTextAlignment(.leading)
                .fixedSize(horizontal: false, vertical: true)
        }
    }
}

struct NoteEntryBody: View {
    let item: NoteBodyItem
    let minLineLimit: Int
    let onSave: (String, String) -> Bool

    init(
        item: NoteBodyItem,
        minLineLimit: Int = 2,
        onSave: @escaping (String) -> Bool
    ) {
        self.item = item
        self.minLineLimit = minLineLimit
        self.onSave = { text, _ in onSave(text) }
    }

    init(
        item: NoteBodyItem,
        minLineLimit: Int = 2,
        onSaveWithPreviousText: @escaping (String, String) -> Bool
    ) {
        self.item = item
        self.minLineLimit = minLineLimit
        self.onSave = onSaveWithPreviousText
    }

    var body: some View {
        switch item.role {
        case .note:
            bodyContent(rendersMarkdown: true)
        case .user:
            HStack(alignment: .top, spacing: 0) {
                Spacer(minLength: 24)
                bubble(rendersMarkdown: false)
            }
        case .assistant:
            HStack(alignment: .top, spacing: 0) {
                bubble(rendersMarkdown: true)
                Spacer(minLength: 24)
            }
        }
    }

    private func bubble(rendersMarkdown: Bool) -> some View {
        bodyContent(rendersMarkdown: rendersMarkdown)
            .padding(.horizontal, 11)
            .padding(.vertical, rendersMarkdown ? 9 : 8)
            .background(
                rendersMarkdown ? Color.primary.opacity(0.045) : Color.accentColor.opacity(0.12),
                in: RoundedRectangle(cornerRadius: 8, style: .continuous)
            )
            .overlay {
                RoundedRectangle(cornerRadius: 8, style: .continuous)
                    .strokeBorder(
                        rendersMarkdown ? Color.primary.opacity(0.10) : Color.accentColor.opacity(0.20),
                        lineWidth: 0.5
                    )
            }
    }

    private func bodyContent(rendersMarkdown: Bool) -> some View {
        ReadableNoteBody(
            markdown: item.text,
            minLineLimit: minLineLimit,
            rendersMarkdown: rendersMarkdown,
            sizesToText: true,
            onSaveWithPreviousText: onSave
        )
    }
}
