---
version: v1.0.41
date: 2026-12-09
prd: prd/prd-2026-12-09-outline-grammar-notes.md
predecessor:
  - tdd/tdd-2026-11-24-note-overlay-update.md
  - tdd/tdd-2026-11-25-notes-context-grammar.md
  - tdd/tdd-2026-11-26-selection-span.md
---

# 目录跳转、语法拆解、音标、笔记气泡与浮窗

## 技术结论

这六件事都是现有路径上的一个错误出口，不需要新窗口、新服务或第二次模型调用。

目录侧栏用的是另一份 `PDFDocument`。它只读 `PDFOutline.destination`，并用 `documentURL` 发跳转。很多目录的页面写在 `PDFActionGoTo` 上，`destination` 为空，点击就被丢掉。`documentURL` 和阅读器保存的文件路径不一定相同，通知到了阅读器也会被路径比较丢掉。跳转成功时 `go(to: page)` 又只滚到页首，所以同一页上的后一节会停错位置。

语法拆解要帮读者读长难句。把选区里每一句补进树里，或把一个从句拆成主语、谓语、宾语，都会让拆解比原文更碎。

音标查的是免费的 dictionaryapi.dev。选择顺序在美式文字缺失时先落到任意一条 `phonetics[].text`，英式音标因此盖过条目顶部的音标。领域服务在词典没有结果时保留模型写的 `phonetic`，缓存里已有的模型音标也不会再查。

AI 笔记把助手消息的正文单独写入现有笔记列表。用户消息还在 `ExplanationSession` 里，保存时没有带上。

拖动手柄对屏幕坐标做增量：每帧把「当前鼠标减上一帧鼠标」加到面板原点上。`didMove` 观察者挂在主队列上，拖动过程中的布局可能先按锚点把原点写回去，下一帧再叠一次位移，差距随拖动距离变大。按下时记下鼠标和原点，之后用两者的差设置原点，布局才不会把位移累加起来。

翻译浮窗的跟随已经做在裁剪区域变化上。`WindowOutsideClickMonitor` 仍把 `scrollWheel` 和 `magnify` 当成点外部。双指滚动发生在主窗口，不在浮窗面板上，于是生成过程中的浮窗被关掉。

## 边界

| 模块 | 职责 |
| --- | --- |
| `OutlineNavigation` | 纯函数。输入是页码和可选的页内 y。没有页码就不跳。y 缺失或为零表示该页顶部。有 y 就停在那一行。 |
| `PDFOutlineSidebarView` | 从 `destination` 或 `PDFActionGoTo` 取出页码和点，用当前打开文档的文件路径发通知。箭头只负责展开。 |
| `PDFKitView.outlineNavigate` | 先取消尚未结束的视口恢复，再在阅读器自己的那一页上执行跳转。 |
| `GrammarTree` | 丢掉空节点、越界子节点和超深度的子节点。一个节点下有三个及以上不超过三个词的叶子时，这些叶子是词性切分，整组丢掉。不把没被分析的原文补成新节点。 |
| `DEFAULT_SENTENCE_PROMPT_TEMPLATE` 与 `PromptTemplateDefaults` | 只要求难句，拆到从句为止。未改过的内置模板随 `templateRevision` 升级。用户改过的模板不覆盖；词性切分仍由 `GrammarTree` 丢掉。 |
| `TranslationDomainService` | 单个英文单词的音标以词典为准。词典没有结果时写成空字符串。短语不查词典，音标为空。 |
| `select_american_phonetic` | 先取标成美式的文字，再取条目顶部的音标，最后才取没有口音标记的文字。有美式音频但没有美式文字时，不用英式文字顶上。 |
| `NoteTextList` | 纯文本笔记继续编码为字符串数组。带角色的笔记编码为 `{role, text}` 数组，并仍能读回旧的字符串数组。替换、删除、追加都保留其余条目的角色。 |
| `ReadingGuideService.saveAssistantMessage` | 保存助手回复时，带上紧挨在它前面的用户消息。内容是「直接解释」时不写用户条目。 |
| 回顾浮窗、阅读笔记、笔记列表 | 共用一个展示：`user` 在右，`assistant` 在左，`note` 仍是 Markdown 块。 |
| `ReadingOverlayDragCapture` | 按下时记录屏幕鼠标和面板原点。拖动中用这个差值设置原点。 |
| `ReadingOverlayPanel` | 用户一开始拖，就同步记下已拖动。此后布局只改大小，沿用拖动留下的原点。 |
| `WindowOutsideClickMonitor` | 只在浮窗外的鼠标按下时关闭。滚动和缩放留给现有的锚点跟随。 |

SwiftUI 视图仍不调用 `BridgeService`。不新增数据库列，不新增词典账号，不新增第二套语法请求。

## 关键规则

### 目录

侧栏文档和 `PDFView` 里的文档是两次打开的。跳转只传递页码、页内 y 和 `selectedDocument.filePath`。阅读器用自己的 `page(at:)` 构造目标。

`PDFOutline.destination?.page` 存在时用它。否则用 `PDFActionGoTo.destination`。两者都没有页面时不发通知。

y 的含义与 `OutlineDestinationPosition` 相同：点是零或缺失时，书签从该页顶部开始，阅读器 `go(to: page)`。点有垂直位置时，用阅读器这一页上的这个点做 `PDFDestination`，再 `go(to:)`。这样同一页的后一节不会停在页首，当前章节高亮仍用原来的视口比较。

`outlineNavigate` 继续先 `cancelPendingViewportRestore()`。路径用打开文档时的路径，不用 `documentURL`。

### 语法

默认提示只让模型收录长难句和复合句。好读的句子不写进 `breakdown`。每个难句的子节点只放到从句，不拆成主语、谓语、宾语或单词。整段没有难句时返回空数组。译文仍覆盖整段选区。

`GrammarTree::normalize` 不再按原文把没分析到的句子补成叶子。修剪之后，如果一个节点有至少三个叶子、且每个叶子不超过三个词，这些叶子整组删除，父节点和它的说明保留。两个短宾语这种少量并列仍然留下。

根节点多于一个，或任一节点有子节点时，用树块显示。编号列表只留给旧缓存里「唯一一块、且没有子节点」的结果。

`SettingsView` 里的句子模板和 Rust 默认模板一起改，`templateRevision` 加一。

### 音标

`fetch_phonetic_override` 对单个单词：词典返回文字就用它；返回空、失败或超时就把结果里的 `phonetic` 设为空。缓存命中且原来已有音标时也再查一次，然后同样覆盖或清空。短语和多词直接把 `phonetic` 设为空，不发词典请求。

`select_american_phonetic` 的顺序改为：美式音频所附的非空文字、条目顶部 `phonetic`、没有口音标记的 `phonetics[].text`。标成英式的文字只有在前三项都不存在时才使用。查找词继续用去掉首尾空白后的单词，地址仍是 `https://api.dictionaryapi.dev/api/v2/entries/en/`。

### 笔记气泡

一条普通笔记仍是 JSON 字符串数组。出现 `user` 或 `assistant` 时，整条笔记写成 JSON 对象数组，字段只有 `role` 和 `text`。`role` 为 `note` 的对象与旧字符串等价。解码时两种形状都接受。搜索和导出继续把各条目的文字连起来，导出不带气泡。

`replacingItem`、`removingItem`、`appending` 在写回时保留没被改到的角色。编辑一个气泡只改该条目的文字。追加的手写内容是 `note`，排在气泡下面，仍按 Markdown 显示。

保存助手消息时，在会话里找这条消息的前一条。前一条是 `user`，且正文里有用户输入的提问，就作为 `user` 条目写在助手正文前面，助手正文是 `assistant`。正文是「直接解释」，或是「直接解释」再加上图片文件名时，视为留空，只写助手正文，编码成原来的单条笔记。用户写了文字并附了图片时，图片文件名留在用户条目里。

三个笔记表面用同一个视图读 `NoteTextList` 的条目。连续的 `user` 与 `assistant` 画成一组：用户靠右，底色用 `accentColor` 的浅色；AI 靠左，底色用 `primary` 的浅色。颜色和导读面板里已有的气泡一致。用户文字用纯文本，AI 用现有的 `MarkdownText`。单独的 `assistant` 只画左侧。`note` 走原来的阅读态。

### 拖动

`mouseDown` 记录 `NSEvent.mouseLocation` 和面板 `frame.origin`。`mouseDragged` 把原点设为 `按下原点 + (当前鼠标 - 按下鼠标)`。不把每一帧的增量再加到可能已被布局改写的原点上。

拖动开始时同步标记这扇面板已被用户移动。`NSWindow.didMoveNotification` 的观察者改为同步执行，避免标记要等本次拖动返回后才生效。`layoutPanel` 在已拖动时只更新大小，原点用面板当前的原点。`customCenter` 不参与面板位移。

### 滚动

`WindowOutsideClickMonitor` 的事件只保留 `leftMouseDown` 和 `rightMouseDown`。浮窗面板上的事件仍视为内部。主窗口上的滚动和缩放不再调用 `onDismiss`。

`followTranslationAnchor` 继续在裁剪区域变化时移动锚点，不更换 `generation`，进行中的翻译不重来。用户已经拖动过时，面板保持拖开的位置。

## 测试与运行时验收

- `OutlineNavigation`：无页码不产生跳转；y 缺失或为零表示页顶；有 y 时目标带上这个 y。
- `GrammarTree`：一个从句被拆成主语、状语、谓语、宾语时，这些叶子被丢掉，从句本身还在；只有两个短宾语时仍然保留；模型只返回一个难句时，不把前后的句子补进来。
- `select_american_phonetic`：美式文字优先；只有英式文字和顶部音标时用顶部音标；三项都没有时才用英式文字。现有「英式文字优先于顶部音标」的断言改掉。
- `TranslationDomainService`：单词查不到、超时，音标为空；短语音标为空且不查询；缓存里已有模型音标时，词典结果会覆盖它，词典没有结果时变为空。
- `NoteTextList`：旧的字符串数组仍解码为普通笔记；带 `user` 与 `assistant` 的数组往返后角色还在；替换其中一条、再追加一条普通笔记，其余角色不变。
- 目录点击、拖动跟手、生成过程中的双指滚动和缩放、三个表面上的左右气泡，需要在运行中的应用里看。上述测试不能代替这些交互。
