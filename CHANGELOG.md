# Changelog

LumenPDF 的版本记录由人工/AI 维护。每个版本只记录对用户或后续开发有意义的变化，并为具体变更附上对应的 GitHub commit URL。

---
## [1.0.43](https://github.com/hedon954/lumen-pdf/compare/v1.0.42..v1.0.43) - 2026-12-13

这一版让安装包下载和检查更新使用同一套代理。开着代理时先走代理；这条路连不上，或下到的文件和摘要不一致时，再自动直连。没开代理时直接连接。

### 修复

- 下载安装包跟随当前系统代理或环境变量代理。SOCKS 由代理解析域名。代理路线失败或摘要不符时再直连一次，直连成功则继续安装。两条路都失败时附上不含签名的具体原因（[b365829](https://github.com/hedon954/lumen-pdf/commit/b365829e92dddbd5fdd1ef60e851c1c06f216f53)）。

---
## [1.0.42](https://github.com/hedon954/lumen-pdf/compare/v1.0.41..v1.0.42) - 2026-12-12

这一版让检查更新直接使用发布信息里磁盘映像的 SHA-256。没有这份摘要时才读取校验文件。传输失败会附上不含签名的具体原因。

### 修复

- 检查更新使用发布响应里磁盘映像的 SHA-256。没有这份摘要时才读取 `.dmg.sha256`。下载后的安装包仍与摘要比对，不一致则不替换当前应用（[1e62322](https://github.com/hedon954/lumen-pdf/commit/1e62322a89b4df39974f4b457348e42148c4f148)）。
- 检查更新的传输失败会写出内层原因，例如连不上、超时或跳转不被允许，并去掉临时链接上的签名参数（[1e62322](https://github.com/hedon954/lumen-pdf/commit/1e62322a89b4df39974f4b457348e42148c4f148)）。

---
## [1.0.41](https://github.com/hedon954/lumen-pdf/compare/v1.0.40..v1.0.41) - 2026-12-09

这一版让目录跳到书签所在的那一行，语法只拆长难句并停在从句。单词音标只用来自词典的结果。保存 AI 解释时带上用户提问。阅读浮窗的拖动跟着手，翻译过程中滚动不再关掉浮窗。

### 主要变化

- 点目录条目会落到书签指向的那一页、那一行。条目如果写的是「转到页面」动作，同样跳转。没有页面目标的条目不改变阅读位置（[c45c427](https://github.com/hedon954/lumen-pdf/commit/c45c427e4029e4ef8fea5ea6c68d2d93b8c1ca6d)）。
- 语法拆解只收录长难句和复合句，拆到从句为止。好读的句子留在译文里。一个从句不再拆成主语、谓语、宾语或单个词。已缓存的译文再次打开时也会去掉这一层单词切分（[c45c427](https://github.com/hedon954/lumen-pdf/commit/c45c427e4029e4ef8fea5ea6c68d2d93b8c1ca6d)）。
- 单词音标只采用免费词典的结果，优先美式。词典没有、请求失败或超时时留空，不再显示模型当场写的音标。短语和整句不显示音标（[c45c427](https://github.com/hedon954/lumen-pdf/commit/c45c427e4029e4ef8fea5ea6c68d2d93b8c1ca6d)）。
- 保存 AI 解释时带上触发这句回复的用户提问。笔记里用户的话在右侧，AI 的解释在左侧。短气泡按文字收缩，长内容才换行（[c45c427](https://github.com/hedon954/lumen-pdf/commit/c45c427e4029e4ef8fea5ea6c68d2d93b8c1ca6d)）。

### 修复

- 拖动阅读浮窗时，位移按按下时的鼠标和浮窗位置计算，不再越拖越偏（[c45c427](https://github.com/hedon954/lumen-pdf/commit/c45c427e4029e4ef8fea5ea6c68d2d93b8c1ca6d)）。
- 翻译还在生成时，双指滚动和缩放只移动页面，不再把浮窗关掉（[c45c427](https://github.com/hedon954/lumen-pdf/commit/c45c427e4029e4ef8fea5ea6c68d2d93b8c1ca6d)）。

---
## [1.0.40](https://github.com/hedon954/lumen-pdf/compare/v1.0.39..v1.0.40) - 2026-11-27

这一版把文库做成顶部标签，并让设置窗口用上和主窗口一样的原生侧栏。

### 主要变化

- 顶部固定为「文库」「阅读」「单词」「笔记」。点「文库」打开当前书架并收起左侧目录，回到阅读时目录按进入前的状态恢复。封面不再铺底色，书名在封面下，页码和最近阅读时间同一行，当前层按最近打开倒序（[a96acc6](https://github.com/hedon954/lumen-pdf/commit/a96acc619d2db1e0ca1378f066bf76f0530f300f)）。
- 设置窗口改成独立窗口，侧栏样式与主阅读窗口一致：浮起侧栏、当前页标题居中、「保存设置」在右下角，红黄绿三个按钮都可用。展开侧栏时详情列不再先撑宽再跳回（[3fc6aa1](https://github.com/hedon954/lumen-pdf/commit/3fc6aa141009714bef2b637d0b87ea934091bf6f)）。

---
## [1.0.39](https://github.com/hedon954/lumen-pdf/compare/v1.0.38..v1.0.39) - 2026-11-27

这一版把文库改成可以嵌套的书架，并让检查更新和翻译走当前系统代理。

### 主要变化

- 工具栏「文库」打开阅读区里的书架。文件夹是一层书架，里面可以再放书架或 PDF。已经在文库里的书留在根上。封面更大，每一排底下不再画横杆。导入文件夹会建成同名书架；包含子文件夹时，子目录成为嵌套书架（[243d1ee](https://github.com/hedon954/lumen-pdf/commit/243d1ee122f16146fca84a560f940821ca753800)）。
- 删除书架、删除一本书或清空文库前，会说明将删除的笔记条数和单词语境条数。只清这些书自己的笔记和语境，同一个单词在其他书里的语境会留下。导入后的撤回仍然不删笔记和单词（[243d1ee](https://github.com/hedon954/lumen-pdf/commit/243d1ee122f16146fca84a560f940821ca753800)）。

### 修复

- 检查更新和翻译按当前系统代理连接。HTTP、HTTPS 隧道和 SOCKS 使用系统里当时的端口；代理开、关或改端口后，下一次请求就跟着变。本机地址仍然直连（[de2de06](https://github.com/hedon954/lumen-pdf/commit/de2de06a3539121a04942256e8b995e7265db769)）。
- 去掉已经用不上的 UniFFI 构建依赖，发布编译不再提示未使用依赖（[b7ff7ec](https://github.com/hedon954/lumen-pdf/commit/b7ff7ecb0ae6597c4226bbc4446b6cdd13c4cab9)）。

---
## [1.0.38](https://github.com/hedon954/lumen-pdf/compare/v1.0.37..v1.0.38) - 2026-11-27

这一版让翻译跟着用户实际选中的文字走。滚动和缩放不再关掉翻译浮窗。检查更新失败时会显示接口返回的错误，并可以重试。

### 主要变化

- 选中一整句时，译文和语法只分析这一句。页面停在两句或两页交界时，语境用选中的那一句。从上一页拖到下一页时，上一页的文字仍在，并且排在前面（[767f095](https://github.com/hedon954/lumen-pdf/commit/767f095cede2ac374a66714226aaf8f3b1d34eaa)）。
- 翻译浮窗打开后，双指滚动和缩放不再关闭浮窗，浮窗跟着选区移动（[767f095](https://github.com/hedon954/lumen-pdf/commit/767f095cede2ac374a66714226aaf8f3b1d34eaa)）。
- 检查更新失败时，面板保留失败说明，并附上接口返回的原文。额度用尽和其他失败不再都写成无法连接，失败后可以直接重试（[7a14a8c](https://github.com/hedon954/lumen-pdf/commit/7a14a8cf071c6a337d34a7b0221b08001e2b0241)）。

---
## [1.0.37](https://github.com/hedon954/lumen-pdf/compare/v1.0.36..v1.0.37) - 2026-11-25

这一版把笔记渲染成 Markdown，查词带上完整原句，临时翻译选区从纸面浮起，长句语法按从属关系展开成树。

### 主要变化

- 阅读 Inspector、原文回顾和笔记列表在未编辑时按 Markdown 显示加粗、标题和分隔线。点进笔记仍改源码并自动保存，按 Esc 或「完成」回到渲染结果。长笔记可以滚到末尾（[f2b2755](https://github.com/hedon954/lumen-pdf/commit/f2b2755876b210fff51bc42f4095a6dca5219cdb)）。
- 查词语境按选区位置取页面上的完整原句。句首专名、句首已高亮、跨行和目标词是第二个词时都保留句首。完整单词不会被改成旁边更长的词（[f2b2755](https://github.com/hedon954/lumen-pdf/commit/f2b2755876b210fff51bc42f4095a6dca5219cdb)）。
- 临时翻译选区是浮起的亮黄标牌，只盖住实际选中的文字，黑字保持可读。已保存高亮仍是贴在纸上的黄色。翻译完成后浮窗保持打开（[f2b2755](https://github.com/hedon954/lumen-pdf/commit/f2b2755876b210fff51bc42f4095a6dca5219cdb)）。
- 长句语法先看整句，再按主干、从句和修饰成分嵌套展开。每一层有一句作用说明，默认展开整句和主干，更深的从句先收着。标点和单独的 and / or / but 不单独占一行（[f2b2755](https://github.com/hedon954/lumen-pdf/commit/f2b2755876b210fff51bc42f4095a6dca5219cdb)）。

---
## [1.0.36](https://github.com/hedon954/lumen-pdf/compare/v1.0.35..v1.0.36) - 2026-11-24

这一版收紧笔记入口，让阅读浮窗可以拖出窗口，并让检查更新和换包后的 API Key 不再反复打断阅读。

### 主要变化

- 只有写了内容的笔记才显示页面上的笔记按钮。空笔记、空白笔记和尚未写笔记的自由划线不再出现按钮；同一段划线跨页也只保留一个按钮（[c0c46a9](https://github.com/hedon954/lumen-pdf/commit/c0c46a97ff514a55b35c21acb8f375891a806ea5)）。
- 翻译、添加笔记和回顾笔记的浮窗可以拖到应用窗口外面。点到其他应用不会关闭，点回 LumenPDF 里浮窗以外的位置才会关闭。浮窗不再带边框阴影和指向箭头（[c0c46a9](https://github.com/hedon954/lumen-pdf/commit/c0c46a97ff514a55b35c21acb8f375891a806ea5)）。
- 翻译浮窗底部可以给当前选区高亮或取消高亮（[c0c46a9](https://github.com/hedon954/lumen-pdf/commit/c0c46a97ff514a55b35c21acb8f375891a806ea5)）。
- 「检查更新」会立刻打开面板并显示正在检查。已是最新、查询失败和发现新版本都在同一面板说明，发布说明按 Markdown 显示。确认安装后，应用先保存阅读位置再退出，由一个已脱离的助手替换应用并重新打开（[c0c46a9](https://github.com/hedon954/lumen-pdf/commit/c0c46a97ff514a55b35c21acb8f375891a806ea5)）。
- API Key 加密保存在本机应用数据目录。重新构建或安装新的 DMG 后直接读取，不再弹出钥匙串密码（[c0c46a9](https://github.com/hedon954/lumen-pdf/commit/c0c46a97ff514a55b35c21acb8f375891a806ea5)）。
- `make upgrade` 只编译当前 Mac 的架构，沿用已有编译和绑定缓存，不再每次制作 DMG。产物与已安装副本相同时不替换（[c0c46a9](https://github.com/hedon954/lumen-pdf/commit/c0c46a97ff514a55b35c21acb8f375891a806ea5)）。

### 修复

- 划选文本后点操作栏「笔记」，笔记输入框会再次出现在选区旁边（[c0c46a9](https://github.com/hedon954/lumen-pdf/commit/c0c46a97ff514a55b35c21acb8f375891a806ea5)）。

---
## [1.0.35](https://github.com/hedon954/lumen-pdf/compare/v1.0.34..v1.0.35) - 2026-11-24

这一版在导入时保留 PDF 书库副本，记录实际阅读时长，并改善翻译选区、跨行笔记入口和阅读位置恢复。

### 主要变化

- 打开或导入 PDF 时在书库保留副本，按内容识别重复文件，保留原始文件。迁移已有文库前备份数据库，缺失的源文件会保留在列表中并标明状态。([e4fc658](https://github.com/hedon954/lumen-pdf/commit/e4fc65805f46e801cdcd6e3b4c6371f6ef33894d)) ([14e689a](https://github.com/hedon954/lumen-pdf/commit/14e689a2d16b32fd3ece7a3af408dc10a3a393f9))
- 在阅读窗口处于前台且有近期操作时统计阅读时长，将每段时长追加到本地阅读日志。([84b24ad](https://github.com/hedon954/lumen-pdf/commit/84b24ad25b360e91dd8b64579f815e5554062de6))

### 修复

- 翻译选区改用黄色荧光笔效果，保留文字对比度。选词翻译优先从页面可见文字中提取上下文。([0d6a295](https://github.com/hedon954/lumen-pdf/commit/0d6a295b52d39f9f76d503929a87e686398bc800))
- 连续跨行划线共用一个笔记入口。目录依据页内阅读位置切换当前章节，关闭后恢复最近的阅读位置。([0d6a295](https://github.com/hedon954/lumen-pdf/commit/0d6a295b52d39f9f76d503929a87e686398bc800))
- 对齐 Extra Config 编辑器的当前行高亮、文字和行号。([0d6a295](https://github.com/hedon954/lumen-pdf/commit/0d6a295b52d39f9f76d503929a87e686398bc800))

---
## [1.0.34](https://github.com/hedon954/lumen-pdf/compare/v1.0.33..v1.0.34) - 2026-10-15

这一版可以在应用内检查官方发布的新版本。确认后会下载安装包、校验后替换当前应用并重新打开；笔记、单词和阅读进度都会保留。

### 主要变化

- 应用菜单「检查更新…」和设置中的「更新」页可以检查新版本。「启动时检查更新」默认开启：成功检查后 6 小时内不再自动查询，失败则 15 分钟内不重复（[50b15d9](https://github.com/hedon954/lumen-pdf/commit/50b15d9a6a11d0d42b2bdad9fe07d3cf868d58ea)）。
- 发现更高的稳定版时，主窗口会出现提示。确认后下载磁盘映像并校验，再替换当前安装位置的应用并重新打开（[50b15d9](https://github.com/hedon954/lumen-pdf/commit/50b15d9a6a11d0d42b2bdad9fe07d3cf868d58ea)）。
- 从磁盘映像或系统隔离副本运行，或安装目录不可写时，不替换当前副本，并把安装包放到「下载」中（[50b15d9](https://github.com/hedon954/lumen-pdf/commit/50b15d9a6a11d0d42b2bdad9fe07d3cf868d58ea)）。

---
## [1.0.33](https://github.com/hedon954/lumen-pdf/compare/v1.0.32..v1.0.33) - 2026-10-04

这一版可以从文件夹把 PDF 加入文库。默认只读取所选文件夹这一层，需要时再包含子文件夹；导入结果可以撤回，也可以清空文库列表，笔记、单词和磁盘文件都会保留。

### 主要变化

- 工具栏、文库弹层、空状态和「文件」菜单可以导入文件夹。默认只加入这一层的 PDF，勾选「包含子文件夹」后才会进入子文件夹；隐藏文件、包内文件和符号链接不会加入。已在文库中的文件保持进度和排序，当前正在读的文档不会被换掉（[f8bf4cf](https://github.com/hedon954/lumen-pdf/commit/f8bf4cf6f0a2bed51782e17117a40fb1f9d0ccfb)）。
- 成功加入文件后，提示上提供「撤回」，只把这次新加入的 PDF 移出文库；若当时正在读其中一本，会关闭它（[f8bf4cf](https://github.com/hedon954/lumen-pdf/commit/f8bf4cf6f0a2bed51782e17117a40fb1f9d0ccfb)）。
- 文库弹层可以清空列表。确认后移出全部 PDF，不删除笔记、单词和磁盘文件；从笔记或单词再次打开时会重新加入文库。弹层标题改为「文库」（[f8bf4cf](https://github.com/hedon954/lumen-pdf/commit/f8bf4cf6f0a2bed51782e17117a40fb1f9d0ccfb)）。

---
## [1.0.32](https://github.com/hedon954/lumen-pdf/compare/v1.0.31..v1.0.32) - 2026-09-10

这一版统一翻译与笔记的带箭头浮窗及点外关闭行为，修正长音标布局和划线笔记入口，并补齐笔记快速追加与编辑删除；从系统打开 PDF 时也会切换到目标文档并恢复阅读位置。

### 主要变化

- 翻译、添加笔记和回顾笔记共用带箭头的薄材质背景、圆角与阴影；点击正文、侧栏、Inspector 或工具栏关闭旧弹窗，原点击继续生效，重新选区也不会留下重叠弹窗（[bee6473](https://github.com/hedon954/lumen-pdf/commit/bee64732f38dc78cd8670a5f98b9de58788d425c)）。
- 回顾笔记底部可快速追加，现有条目支持自动保存编辑、单条删除和当前选区的全部删除；防止追加或删除后的延迟编辑覆盖其他条目（[bee6473](https://github.com/hedon954/lumen-pdf/commit/bee64732f38dc78cd8670a5f98b9de58788d425c)）。

### 修复

- 从 Finder「打开方式」等系统入口打开 PDF 时，切换到目标文档与阅读页，并沿用逐文档阅读位置恢复；重复打开当前文件保持视口（[bee6473](https://github.com/hedon954/lumen-pdf/commit/bee64732f38dc78cd8670a5f98b9de58788d425c)）。
- 长音标与原文自然换行，修正单词被挤掉、大块留白及箭头换边后宽度反馈收缩的问题（[bee6473](https://github.com/hedon954/lumen-pdf/commit/bee64732f38dc78cd8670a5f98b9de58788d425c)）。
- 尚未填写笔记的自由划线也显示笔记入口；跨页笔记在各划线页面保留入口，点击可打开对应笔记（[bee6473](https://github.com/hedon954/lumen-pdf/commit/bee64732f38dc78cd8670a5f98b9de58788d425c)）。

---
## [1.0.31](https://github.com/hedon954/lumen-pdf/compare/v1.0.30..v1.0.31) - 2026-09-02

这一版把单词与句子翻译改成更接近 macOS Look Up 的阅读体验：选区保持黄色轻阴影强调，实色浮窗用箭头指向原文并支持拖动；标题排版、按钮和长句显示也更紧凑完整，同时修复流式译文已经完成后仍持续等待的问题。

### 主要变化

- 单词与跨行句子选区会保留真实 PDFKit 选区，并叠加黄色高亮与轻阴影；翻译浮窗使用不透明圆角卡片和锚定箭头，靠近选区显示，支持拖动且不会透出后方 PDF（[7b42805](https://github.com/hedon954/lumen-pdf/commit/7b4280559e74b8890ff0c651d3f27c9a0a44f3b9)）。
- 顶部统一为拖拽、播放、重试、关闭四个等大紧凑按钮；单词与音标同行，长句原文会完整换行而不截断；宽度、自动高度和窗口高度上限继续沿用既有逻辑（[7b42805](https://github.com/hedon954/lumen-pdf/commit/7b4280559e74b8890ff0c651d3f27c9a0a44f3b9)）。

### 修复

- 浮窗初始位置和拖动后的箭头按根层与浮层局部坐标正确指向选区，避免靠近侧栏或 Inspector 时偏离高亮文字（[f87d008](https://github.com/hedon954/lumen-pdf/commit/f87d008696f93c08f3e997e389ac42f940e7ac80)）。
- 译文 JSON 闭合、收到 `finish_reason` 或 `[DONE]` 后立即结束流式等待；词典音标额外等待最多约 1.5 秒，避免翻译已完成仍一直转圈（[067290d](https://github.com/hedon954/lumen-pdf/commit/067290d8cf251309004c3c6970579b4c98af21d2)）。

---
## [1.0.30](https://github.com/hedon954/lumen-pdf/compare/v1.0.29..v1.0.30) - 2026-08-26

这一版完善了 ⌘F 搜索和阅读标注的系统交互：搜索框打开即聚焦，笔记结果会跳到对应页并恢复完整选区；标注撤回采用系统 UndoManager，保留最近 50 个操作，并让笔记撤回 / 重做与数据库原子同步。

### 主要变化

- ⌘F 搜索浮层首次打开或重复唤起时都会自动聚焦输入框；点击笔记结果会打开右侧笔记、跳到起始页，并把单页或跨页关联文本恢复为 PDFKit 当前选区（[8572711](https://github.com/hedon954/lumen-pdf/commit/8572711aafaee2616286bd47822f46e8fbde7e3e)）。
- 阅读标注接入窗口级标准 UndoManager：保留最近 50 个顶层操作，支持 ⌘Z / ⇧⌘Z，跨页标注或合并多条笔记只占一个历史项；文本框有焦点时仍优先撤回文字（[8572711](https://github.com/hedon954/lumen-pdf/commit/8572711aafaee2616286bd47822f46e8fbde7e3e)）。

### 修复

- 笔记撤回 / 重做改用 SQLite 原子前后快照，原样保留 ID、创建时间、正文、笔记和跨页几何，避免重做后出现重复笔记或顺序变化；自由高亮和划线撤回后也会立即同步本地存储（[8572711](https://github.com/hedon954/lumen-pdf/commit/8572711aafaee2616286bd47822f46e8fbde7e3e)）。

### 工程与文档

- 精简 release-tag 默认流程，仅保留版本、中文变更记录、提交、annotated tag 与远端确认，耗时打包和产物审计改为按需执行（[3a4e267](https://github.com/hedon954/lumen-pdf/commit/3a4e26797a75588aa0093bef783c5a9ebf2896c6)）。
- 更新 README：补齐工作区搜索、标注撤回和自定义 LLM 等近期能力，并把下载入口、文档链接改到当前 Releases 与文档索引。

---
## [1.0.29](https://github.com/hedon954/lumen-pdf/compare/v1.0.28..v1.0.29) - 2026-08-25

这一版补齐阅读动作闭环：搜索时更容易聚焦当前入口，翻译后可直接进入 AI 解释，跨页笔记划线会完整保存和恢复；LLM 设置也支持自定义兼容端点，并收缩了 Rust、Swift 与 UniFFI 之间的重复路径。

### 主要变化

- 工作区搜索改用可控的小半径失焦和清晰的实体控件，避免背景毫无区分或被系统材质过度模糊；翻译成功后可从保存按钮左侧直接进入同一选区的「AI 解释」（[f097c1f](https://github.com/hedon954/lumen-pdf/commit/f097c1f4a7825c68cad27e1c067dbf8a2504b672)）。
- LLM 服务商菜单增加「其他」：自定义 OpenAI 兼容端点不会被内置预设覆盖，并可在切换回来时恢复先前填写的 Base URL、模型和 Extra Config（[9afbb62](https://github.com/hedon954/lumen-pdf/commit/9afbb625042f31b95a8242599b4b56e1c6054b11)）。

### 修复

- 笔记划线与自由划线改为共享同一份逐页选区几何；跨页笔记会在每个正文页落笔，重启后完整恢复，删除、合并、撤销和重做也覆盖全部关联页面，同时兼容历史单页笔记（[f097c1f](https://github.com/hedon954/lumen-pdf/commit/f097c1f4a7825c68cad27e1c067dbf8a2504b672)）。

### 工程与文档

- 删除未使用的非流式翻译、笔记导出和查询桥接，合并重复的标注、设置与日志辅助路径；Extra Config 的默认值改由 Rust 请求侧单源提供，减少 Swift 与 UniFFI 的平行规则（[fdaf6a4](https://github.com/hedon954/lumen-pdf/commit/fdaf6a4575501908e3467c9d4f0423fc2797c299)、[9e48bdb](https://github.com/hedon954/lumen-pdf/commit/9e48bdb10f848ee43491021374e5927cdec24884)）。

---
## [1.0.28](https://github.com/hedon954/lumen-pdf/compare/v1.0.27..v1.0.28) - 2026-08-21

这一版让阅读窗口可以用 ⌘F 搜索笔记和划线，LLM 设置里能看见并修改 Extra Config（含关闭 thinking 的默认字段），调用日志可以展开实际发出的完整 HTTP 请求，并修了邻近划线误删、小节标题误入选区等问题。

### 主要变化

- 主阅读窗口支持 ⌘F / 菜单「查找…」/ 工具栏放大镜：弹出居中搜索条，默认只搜笔记和划线，需要时再打开单词、原文和 AI；选中结果后跳到对应位置（[e23e63f](https://github.com/hedon954/lumen-pdf/commit/e23e63f6e224efca17b90fb6ec10f292b8be9154)、[748a37c](https://github.com/hedon954/lumen-pdf/commit/748a37cbf3cbdd3e73d9be25d948be575eb5e057)、[119db28](https://github.com/hedon954/lumen-pdf/commit/119db286887d3266795c478c835b962f2e3dec52)）。
- LLM 设置增加 Extra Config：未改时显示当前服务商关闭 thinking 的默认 JSON，改了并保存后用你的；清空恢复默认，保存 `{}` 表示不附加任何字段。回车按层级缩进，工具栏画笔才整段格式化；官方 API Key 链接在配置表单外右下角（[409e574](https://github.com/hedon954/lumen-pdf/commit/409e57412d108884796a587651dd24b94473bd1e)、[a2f8a41](https://github.com/hedon954/lumen-pdf/commit/a2f8a410665b4e44957aa27b0c025c0f1884939f)、[e7ae9b7](https://github.com/hedon954/lumen-pdf/commit/e7ae9b714f6eef552a9eaa18125f3066e1e7c113)、[a0156f6](https://github.com/hedon954/lumen-pdf/commit/a0156f6b34d2e7af99cae3d45bf1ab3caf9f417d)）。
- 调用日志详情可展开实际发出的 `/chat/completions` 请求（含 Extra Config）；API Key 脱敏为 `Bearer ***`，图片 data URL 只保留省略说明。缓存命中会标明未发 HTTP（[b93f9dd](https://github.com/hedon954/lumen-pdf/commit/b93f9dd3f8782a3c6482494f2933e50b469fd296)）。

### 修复

- 邻近新划线不再用多行包围盒误删未选中的旧行，改为按文本行一维区间合并或取消（[5297775](https://github.com/hedon954/lumen-pdf/commit/529777580b1eaba81566d6b71c66c7b657c7a9b8)）。
- 同页小节标题若未被高亮、且其词组已出现在正文中，不再进入翻译原文；设置保存失败只在设置页保存栏提示（[ed1e43a](https://github.com/hedon954/lumen-pdf/commit/ed1e43a3e8e432c5db01ea14ee097952e00538e7)）。
- ad-hoc 安装缺少 Keychain entitlement 时改为写入普通钥匙串，避免保存设置失败（[63a0a3f](https://github.com/hedon954/lumen-pdf/commit/63a0a3fef160e3268cb536fecd9fd9ce3db55033)）。
- 期望 JSON 的模型输出会先做 json repair 再解析，减少围栏、尾逗号或截断导致的解析失败（[88f6fa7](https://github.com/hedon954/lumen-pdf/commit/88f6fa752678b04ef88df0bbfc1036080e64463b)）。
- 阿里内部网关按百炼方式关闭 thinking，避免请求里缺 `enable_thinking`（[8aee5f3](https://github.com/hedon954/lumen-pdf/commit/8aee5f3fa582c475b4ab4762cef5fc3572b05aa6)）。

---
## [1.0.27](https://github.com/hedon954/lumen-pdf/compare/v1.0.26..v1.0.27) - 2026-08-20

这一版让翻译失败原因更容易看懂，并修复设置里 API Key 和模型重启后丢失的问题。

### 主要变化

- 翻译失败时改用结构化卡片：用户可读的原因作为标题，模型和业务码做成摘要，技术详情默认折叠（[ede502e](https://github.com/hedon954/lumen-pdf/commit/ede502e3ab526b64548f6f94e46c2e7ac977f6fb)）。

### 修复

- 保存 LLM 设置会先写入钥匙串再写入偏好设置；读写 API Key 使用与请求相同的 Base URL 规范化规则，写入失败不再显示已保存，重启后 Key 和模型会正确恢复（[a03a145](https://github.com/hedon954/lumen-pdf/commit/a03a145db4089242da8510b9341f54b1463965fc)）。

---
## [1.0.26](https://github.com/hedon954/lumen-pdf/compare/v1.0.25..v1.0.26) - 2026-08-20

这一版让已有笔记可以直接改、停顿后自动保存，并让翻译浮窗在内容变高时留在第一次出现的位置。

### 主要变化

- Inspector、原文回顾浮窗和笔记列表支持直接编辑笔记；停止输入后自动保存，成功后显示「保存成功」，不再需要单独的保存按钮（[8830fa4](https://github.com/hedon954/lumen-pdf/commit/8830fa444f5fdfeec1fff427b31a8aa3d7151a4c)）。
- 翻译浮窗首次定位后锁定位置，翻译完成、内容变高时不再换边闪跳（[8830fa4](https://github.com/hedon954/lumen-pdf/commit/8830fa444f5fdfeec1fff427b31a8aa3d7151a4c)）。

### 工程与文档

- 补全 v1.0.22 起缺失的成对 PRD/TDD，并把版本、日期、前序后续放到 YAML frontmatter（[eb14115](https://github.com/hedon954/lumen-pdf/commit/eb14115af6732fef0bcbbb7ece306d77b1c9e795)、[9f8c370](https://github.com/hedon954/lumen-pdf/commit/9f8c370b78dddc7ddf07ee43b906b62cef8879db)）。

---
## [1.0.25](https://github.com/hedon954/lumen-pdf/compare/v1.0.24..v1.0.25) - 2026-08-20

这一版让已打开的 PDF 更容易辨认，并对不满意或失败的翻译提供一键重新生成。

### 主要变化

- 「已打开的文件」列表为每个 PDF 显示首页封面缩略图，文件名和阅读进度仍显示在右侧（[fa0e7c7](https://github.com/hedon954/lumen-pdf/commit/fa0e7c7166b3d1d1910b18abb5a9fc15fc0982b8)）。
- 翻译浮窗在成功或失败后提供刷新按钮：失败可以重试，成功会跳过本地缓存重新生成解释（[fa0e7c7](https://github.com/hedon954/lumen-pdf/commit/fa0e7c7166b3d1d1910b18abb5a9fc15fc0982b8)）。

---
## [1.0.24](https://github.com/hedon954/lumen-pdf/compare/v1.0.23..v1.0.24) - 2026-08-19

这一版让跨页划线落到每一页正文上，并把 LLM 失败原因、导读追问和设置窗口补齐：空响应能看出具体原因，追问必须等上一条回复完成，设置窗口也可以拖边缩放。

### 主要变化

- 跨页划线和高亮会为选中的每一页分别落笔；页眉页脚按相邻页在相近位置重复出现的文字识别（页码可以递增），不再因为某行在页顶就丢掉正文（[fcc0bf6](https://github.com/hedon954/lumen-pdf/commit/fcc0bf655d0b1a0968a0a52f572888998e863111)）。
- 设置窗口支持拖动边角缩放，最小约 860×600，并记住上次大小（[fcc0bf6](https://github.com/hedon954/lumen-pdf/commit/fcc0bf655d0b1a0968a0a52f572888998e863111)）。

### 修复

- LLM 空响应不再只显示 JSON `EOF`：会说明空 body、流式协议不匹配或模型未真正生成，并提示到「设置 → 调用日志」查看原始响应（[fcc0bf6](https://github.com/hedon954/lumen-pdf/commit/fcc0bf655d0b1a0968a0a52f572888998e863111)）。
- AI 导读必须等上一条回复完成（成功或失败）才能继续发送；空回复也会显示为失败，避免连续追问没有回答（[fcc0bf6](https://github.com/hedon954/lumen-pdf/commit/fcc0bf655d0b1a0968a0a52f572888998e863111)）。
- 调用日志列表减少重复日期格式化带来的卡顿；超长请求/响应先截断，需要时再展开（[fcc0bf6](https://github.com/hedon954/lumen-pdf/commit/fcc0bf655d0b1a0968a0a52f572888998e863111)）。
- PDF 文本层把同一句话叠了很多遍时，发给模型和写入日志前会折叠成一句（[fcc0bf6](https://github.com/hedon954/lumen-pdf/commit/fcc0bf655d0b1a0968a0a52f572888998e863111)）。

---
## [1.0.23](https://github.com/hedon954/lumen-pdf/compare/v1.0.22..v1.0.23) - 2026-08-15

这一版集中打磨 LLM 设置与阅读浮窗的可用性：调用日志只保留真正的阅读请求，Token 用量可以按天和模型查看，设置反馈更紧凑清晰，翻译浮窗也能在整个阅读窗口内自由移动。

### 主要变化

- Token 与费用页新增最近 26 周的每日调用热点图，支持按模型筛选，并汇总调用次数、Token 与估算费用；调用日志重新整理为更易扫描的状态列表和请求/响应详情，同时移除内部图片能力探测产生的无意义记录（[894881e](https://github.com/hedon954/lumen-pdf/commit/894881e8ae8767a9910321620d09cb7a0c0918ae)）。
- LLM 设置为每个内置服务商提供官方 API Key 申请入口；设置页统一压缩顶部留白、移除重复标题，并把提示词验证结果放到变量说明与编辑器之间，验证按钮通过进度、成功和失败状态动画明确反馈（[894881e](https://github.com/hedon954/lumen-pdf/commit/894881e8ae8767a9910321620d09cb7a0c0918ae)）。
- 翻译浮窗提升到阅读窗口根层，可跨越 PDF、侧栏与检查器自由拖动；保存到单词本或笔记、删除与关闭仍保持原有联动（[894881e](https://github.com/hedon954/lumen-pdf/commit/894881e8ae8767a9910321620d09cb7a0c0918ae)）。

### 修复

- 统一 PDFKit 下划线的 sRGB 红色外观，避免新建、恢复、撤销或重建后显示成黑色；手动拖动浮窗时也能到达窗口四周，不再受自动避让区域限制（[894881e](https://github.com/hedon954/lumen-pdf/commit/894881e8ae8767a9910321620d09cb7a0c0918ae)）。

---
## [1.0.22](https://github.com/hedon954/lumen-pdf/compare/v1.0.21..v1.0.22) - 2026-08-14

这一版把 AI 阅读、LLM 设置和笔记操作串成更可靠的完整流程：解释原文能够自然展开，失败请求可以原位重试，供应商配置会保留各自的 API Key，并新增审计、Token/费用统计与笔记快捷删除。

### 主要变化

- AI 解释中的原文改为独立卡片，只有内容超过最大高度时才显示展开/收起，展开后由正常布局为后续消息腾出空间；LLM 调用失败时会展示具体原因，并可原位重试且用成功结果覆盖失败状态（[1ba719a](https://github.com/hedon954/lumen-pdf/commit/1ba719a87822b1c83a855a45859d905782122350)）。
- 设置页改为系统风格侧边栏，提示词模板使用独立子页并解释所有动态变量；保存前可以校验缺失、未知或不适用的变量，未被用户修改的模板会自动跟随新版系统默认值（[1ba719a](https://github.com/hedon954/lumen-pdf/commit/1ba719a87822b1c83a855a45859d905782122350)）。
- 新增 LLM 调用审计日志、Token 统计和费用估算，记录请求类型、模型、耗时、输入/输出用量及失败原因，便于定位问题和了解使用成本（[1ba719a](https://github.com/hedon954/lumen-pdf/commit/1ba719a87822b1c83a855a45859d905782122350)）。
- 新增 OpenCode Zen 供应商和公开模型目录，并将不同 Base URL 的 API Key 保存在同一个受数据保护的 Keychain 凭据中；来回切换供应商时会自动恢复对应 Key，也会保留本次设置会话中尚未保存的输入（[1ba719a](https://github.com/hedon954/lumen-pdf/commit/1ba719a87822b1c83a855a45859d905782122350)）。
- 笔记弹窗支持直接删除单条笔记或清空当前选区的全部笔记，减少进入右侧笔记页处理的步骤（[1ba719a](https://github.com/hedon954/lumen-pdf/commit/1ba719a87822b1c83a855a45859d905782122350)）。

### 修复

- 修正跨行选区的笔记按钮锚点计算：按 PDF 行序重排选区矩形并使用整组选区边界定位，减少按钮落在图片边缘或错误行上的情况（[1ba719a](https://github.com/hedon954/lumen-pdf/commit/1ba719a87822b1c83a855a45859d905782122350)）。

---
## [1.0.21](https://github.com/hedon954/lumen-pdf/compare/v1.0.20..v1.0.21) - 2026-08-09

这一版统一选区操作栏和笔记等阅读浮层的定位规则，让常用操作默认贴近选区下方，并在空间不足时自动避让，减少遮挡和意外跳位。

### 修复

- 双击单词或拖选句子后，操作栏默认紧贴选区下方；下方空间不足时依次尝试上方、右侧和左侧，大选区无法完全避让时选择遮挡面积最小的位置（[87e8019](https://github.com/hedon954/lumen-pdf/commit/87e801930957fe9e406f293d0b59fe0b04aff567)）。
- 修正根层操作栏的坐标转换和笔记草稿浮层的容器原点，消除操作栏多出一整行间距、笔记窗跳向远处或被裁切的问题；内容高度变化后也会重新评估可用方向（[87e8019](https://github.com/hedon954/lumen-pdf/commit/87e801930957fe9e406f293d0b59fe0b04aff567)）。

### 工程与文档

- 增加选区浮层的方向优先级、最小遮挡、动态尺寸和根坐标转换测试，并补充对应 PRD/TDD，固化统一定位边界（[87e8019](https://github.com/hedon954/lumen-pdf/commit/87e801930957fe9e406f293d0b59fe0b04aff567)）。

---
## [1.0.20](https://github.com/hedon954/lumen-pdf/compare/v1.0.19..v1.0.20) - 2026-08-05

这一版让重新打开文档时更稳定地回到上次阅读的可见位置，并修好翻译等阅读浮层的拖动与关闭体验。

### 修复

- 阅读位置改为优先按页面坐标系中的可视锚点恢复，避免窗口尺寸、分栏宽度和自动缩放变化后，原先按文档高度比例换算出的位置漂移到前几页；布局稳定前会持续对齐，用户主动滚动或显式跳转时立即交还控制权（[b885f21](https://github.com/hedon954/lumen-pdf/commit/b885f2144a48a22508a7ccd0280502fa6efe97a0)）。
- 修复阅读浮层无法点击关闭、无法点外关闭的问题：浮层改为按卡片实际尺寸放置，不再让铺满阅读区的空点击手势吞掉事件；同时把四向箭头做成真正的拖动手柄，缩放热区下移以免盖住关闭按钮（[28e1e7c](https://github.com/hedon954/lumen-pdf/commit/28e1e7cd01e35301c2f243214285ad89ac5288a0)）。

### 主要变化

- 翻译、笔记草稿和笔记回顾浮层统一提供可按住拖动的移动手柄，遮挡正文时可直接挪开（[28e1e7c](https://github.com/hedon954/lumen-pdf/commit/28e1e7cd01e35301c2f243214285ad89ac5288a0)）。

### 工程与文档

- 补充阅读位置锚点恢复与浮层拖动/关闭的 PRD/TDD，并增加 `ReaderViewportGeometry` 与 `PDFViewport` 兼容性的单元测试（[b885f21](https://github.com/hedon954/lumen-pdf/commit/b885f2144a48a22508a7ccd0280502fa6efe97a0)，[0c9298b](https://github.com/hedon954/lumen-pdf/commit/0c9298b13ed370e5d9118094af6368d633e1ccab)）。

---
## [1.0.19](https://github.com/hedon954/lumen-pdf/compare/v1.0.18..v1.0.19) - 2026-07-16

这一版完善 AI 辅助阅读链路：单词解释增加独立词源内容，追问支持原图多模态输入，并让不同 LLM 厂商和模型的配置、发现与切换更加顺手。

### 主要变化

- 将单词解释中的词源或历史故事升级为独立、可选且可持久化的小块；内置提示词采用版本化升级，未修改的旧模板自动更新，用户自定义内容继续保留，并通过新的缓存作用域避免复用旧解释（[000f914](https://github.com/hedon954/lumen-pdf/commit/000f914188346068d20ad843fb36f2006182dc0b)）。
- AI 追问支持直接发送未经压缩的原始图片，并通过模型目录元数据和轻量探测判断多模态能力；只有明确不支持图片时才禁用上传，其他错误继续交由模型侧返回（[000f914](https://github.com/hedon954/lumen-pdf/commit/000f914188346068d20ad843fb36f2006182dc0b)）。
- 内置常见 LLM 厂商及 Base URL，可从兼容的 `/models` 接口获取、搜索和选择模型，同时记住用户使用过的自定义地址与模型，减少重复配置（[000f914](https://github.com/hedon954/lumen-pdf/commit/000f914188346068d20ad843fb36f2006182dc0b)）。

### 修复与体验

- 修复跨页或页面交界处选区无法显示操作栏的问题，并将 AI 追问输入改为最多十行的自然增长编辑器，校正光标、占位文字和附件按钮的布局（[cb99a50](https://github.com/hedon954/lumen-pdf/commit/cb99a5063db48faea4e104f486e4bf34772cc93b)）。

### 工程与文档

- 补充阅读 AI 输入与 LLM 配置发现的 PRD/TDD，并要求后续 PR 使用唯一、语义化且带时间戳的分支名，避免并行任务使用通用分支发生冲突（[000f914](https://github.com/hedon954/lumen-pdf/commit/000f914188346068d20ad843fb36f2006182dc0b)，[311f38f](https://github.com/hedon954/lumen-pdf/commit/311f38fc6a403a0066f793bf5f885534c7472e4f)）。

---
## [1.0.18](https://github.com/hedon954/lumen-pdf/compare/v1.0.17..v1.0.18) - 2026-07-14

这一版优化右侧阅读栏的开关与宽度调整体验，让正文缩放和侧栏拖拽更连贯，同时继续保持当前页和可见阅读位置。

### 修复

- 将右侧阅读栏的打开和关闭改为连续宽度过渡，并由 PDFKit 在布局变化期间统一维护完整视口，避免延迟纠偏造成正文缩放或滚动跳闪（[16e181a](https://github.com/hedon954/lumen-pdf/commit/16e181a9d3d5986f0ab940ef7f76ed910a1a3e67)）。
- 将分界线拖拽中的临时宽度与持久化状态分离，消除 Inspector 逐帧失效及 PDFKit 缩放、主动滚动之间的反馈抖动，松手后仍精确恢复阅读位置（[44301b3](https://github.com/hedon954/lumen-pdf/commit/44301b3e2652b49d2f1916a95c763e29ca101ead)）。

---
## [1.0.17](https://github.com/hedon954/lumen-pdf/compare/v1.0.16..v1.0.17) - 2026-07-14

这一版恢复非容器数据目录，升级后继续直接读取既有的 SQLite 数据库和阅读偏好，避免出现空白的新数据视图。

### 修复

- 移除发布包和 Xcode 工程的 App Sandbox 配置；最终签名不再附加 Sandbox entitlement，使应用继续使用 `~/Library/Application Support/LumenPDF` 与全局 `UserDefaults` 中的既有数据（[2344e26](https://github.com/hedon954/lumen-pdf/commit/2344e2632eb936c1231b5ddb5046f7512288f503)）。

---
## [1.0.16](https://github.com/hedon954/lumen-pdf/compare/v1.0.15..v1.0.16) - 2026-07-14

这一版聚焦阅读现场的连续性：选区操作更可靠，重新打开或最小化后尽可能恢复上次的窗口、视口和阅读工作区布局。

### 主要变化

- 重构文本选区操作栏：根据可用空间避让正文和左右侧栏、在侧栏之上显示、使用透明背景，并在点击其他位置、滚动或缩放后统一关闭，避免浮层残留或遮挡阅读内容（[392dde5](https://github.com/hedon954/lumen-pdf/commit/392dde5032a95ad9b015998d5ef429b9b77d06e1)）。
- 增加完整阅读现场恢复：记住窗口位置和尺寸、PDF 缩放与视口、左右侧栏的显示状态和实际宽度；最小化与退出后重新打开均优先还原这些状态（[4afd8e0](https://github.com/hedon954/lumen-pdf/commit/4afd8e0e7aa360602c522284a60a2fdd627624aa)，[b7b5b36](https://github.com/hedon954/lumen-pdf/commit/b7b5b36b9f33968904ee947dad0afa5043d90395)，[c24e2c9](https://github.com/hedon954/lumen-pdf/commit/c24e2c9bdec2b523e930ac7b49a96a3edab10b9b)，[f79c3b1](https://github.com/hedon954/lumen-pdf/commit/f79c3b13f835bc7d82ac776e9b95febecf4d5517)，[acf4bbd](https://github.com/hedon954/lumen-pdf/commit/acf4bbd0d42dda933913c3c73af0d8216a79c277)）。

### 修复与发布

- 调整 Keychain 存储与签名策略，避免重装时的无效 ACL 访问授权提示；本地和 Release 打包保留 ad-hoc 路径，并确保导出应用的 App Sandbox entitlement 被正确校验（[acf4bbd](https://github.com/hedon954/lumen-pdf/commit/acf4bbd0d42dda933913c3c73af0d8216a79c277)，[8365630](https://github.com/hedon954/lumen-pdf/commit/8365630e4f5f9a11129d18ee289e0aa7e2307d5f)）。
- 对齐发布 tag 摘要与 GitHub Release 页面，并更新提交信息约束，保证发布记录保持面向读者且可追溯（[adbc126](https://github.com/hedon954/lumen-pdf/commit/adbc12649af8e99ba40145ee3c6454805946d686)，[398fb95](https://github.com/hedon954/lumen-pdf/commit/398fb95c3b0c0cea68be16dfa58de9b0be6b442b)）。

---
## [1.0.15](https://github.com/hedon954/lumen-pdf/compare/v1.0.14..v1.0.15) - 2026-07-11

这一版集中修复翻译与笔记浮层在长内容、选区避让和窗口定位上的交互问题，并补齐右侧阅读工作区的笔记与单词管理能力。

### 主要变化

- 将翻译和笔记浮层统一到共用窗口逻辑：浮层随内容自适应增长，最大高度限制为 PDF 阅读器窗口的 80%，超过后改为内部滚动，同时保持选区避让和生成前后位置稳定（[d5f758c](https://github.com/hedon954/lumen-pdf/commit/d5f758c0ce67cc57657b889af94f2c6be9faa01d)，[8fa440d](https://github.com/hedon954/lumen-pdf/commit/8fa440df685f52c8a1fa1aca06fe7534fb78cee3)）。
- 完善右侧阅读工作区：单词和笔记支持删除，笔记内容为空时禁止提交，并恢复页面返回后的快捷操作提示及右侧笔记联动（[8fa440d](https://github.com/hedon954/lumen-pdf/commit/8fa440df685f52c8a1fa1aca06fe7534fb78cee3)）。

### 修复

- 消除词汇编辑保存时未显式处理可选返回值的 Swift 编译警告，保持原有保存交互不变（[9838ef9](https://github.com/hedon954/lumen-pdf/commit/9838ef9a1c0607b478ca98d638c93fb716dd4e02)）。

### 工程与发布

- 发布收尾改为手写维护，GitHub Release 直接读取 `CHANGELOG.md` 中对应版本段落，不再由 git-cliff 自动生成和回写发布记录（[d033dd2](https://github.com/hedon954/lumen-pdf/commit/d033dd22af97588eaae317d9df42a476319a9ee3)，[4a5c10c](https://github.com/hedon954/lumen-pdf/commit/4a5c10c105beec60472927ea5f98d00d98e31b80)）。
- 将发布指南统一为 `release-tag` skill，并通过 `.cursor/skills` 向 Codex 和 Claude 共享同一份仓库级定义，减少多工具间的重复维护（[21267ef](https://github.com/hedon954/lumen-pdf/commit/21267efccaa22e764a6227f6b53cceb61b17cb85)，[5f755ab](https://github.com/hedon954/lumen-pdf/commit/5f755ab221621434e383af9d6c4689d99334c983)）。

---
## [1.0.14](https://github.com/hedon954/lumen-pdf/compare/v1.0.13..v1.0.14) - 2026-07-03

### 主要变化

- 精简阅读器和验证流程，为后续 Swift/Rust 重构后的维护留出更清楚的边界（[f5d8d01](https://github.com/hedon954/lumen-pdf/commit/f5d8d0126e834145d92d4bb71d88c88338dc2aa7)，[c49a91f](https://github.com/hedon954/lumen-pdf/commit/c49a91f2c73ea6fb1f20413c4d64c403afc8694c)）。

### 工程与文档

- 删除临时重构报告，避免计划文档继续污染正式发布资料（[793a18a](https://github.com/hedon954/lumen-pdf/commit/793a18ad8e25ffc23454adb2accfc9eb3243a850)）。

---
## [1.0.13](https://github.com/hedon954/lumen-pdf/compare/v1.0.12..v1.0.13) - 2026-07-03

### 主要变化

- 将阅读导读移入右侧 Reading Inspector，让上下文、笔记和 AI 导读成为阅读器内的稳定工作区（[3cf1cf7](https://github.com/hedon954/lumen-pdf/commit/3cf1cf7f41a4bc478174eabfc68a9e9e89abc851)，[96ce3f7](https://github.com/hedon954/lumen-pdf/commit/96ce3f7b4609151bb56d5baae83f0707fc2022c3)）。

### 修复

- 优化导读失败状态，并让 LLM 配置修改后立即生效（[d4427fd](https://github.com/hedon954/lumen-pdf/commit/d4427fd12d41ebeebe2a4450ee72f02f370fe652)，[a12ff08](https://github.com/hedon954/lumen-pdf/commit/a12ff081e2cf2f87e6681f694fdc176341bcc74c)）。

### 工程与文档

- 补充 Reading Inspector PRD/TDD、实现原则和仓库级工程设计约束（[66998b7](https://github.com/hedon954/lumen-pdf/commit/66998b748080355767e978284274d7301405ce74)，[91a9643](https://github.com/hedon954/lumen-pdf/commit/91a964338f3ead04c2d6f1604f80806623fe9d76)，[ab520b9](https://github.com/hedon954/lumen-pdf/commit/ab520b92ec10b422ff88b1de0b217ad61fc3b461)）。

---
## [1.0.12](https://github.com/hedon954/lumen-pdf/compare/v1.0.11..v1.0.12) - 2026-07-03

### 主要变化

- 增加阅读上下文侧栏，把单词、笔记和 AI 导读串成阅读时可回看的上下文工作流（[59ec108](https://github.com/hedon954/lumen-pdf/commit/59ec1088fdfef0b6cf76584c07d34f412ec70fe2)，[87a7c7f](https://github.com/hedon954/lumen-pdf/commit/87a7c7f329c37f5d031f2139709734612dd3ad94)）。
- 增加划线笔记输入、追加笔记列表，并按选区聚合笔记，保留列表跳转和时间线语义（[b645862](https://github.com/hedon954/lumen-pdf/commit/b645862b9603feb0f6068c948648dfbb37a748c0)，[b4d971b](https://github.com/hedon954/lumen-pdf/commit/b4d971bf2aee7cac822ec538a6ee98a51f3a593d)，[f30e0f5](https://github.com/hedon954/lumen-pdf/commit/f30e0f58d4ceb0fea5ef973670cf37e75a837577)）。
- 支持多轮 AI 追问、聊天式渲染、流式消息跟踪和单条 AI 回复保存（[872e36b](https://github.com/hedon954/lumen-pdf/commit/872e36b8a99c2b2c3103a0fc13b05d40ccfe608c)，[5fc5e40](https://github.com/hedon954/lumen-pdf/commit/5fc5e4012e524bfc13f33f48454740737568aaf0)，[a475e2b](https://github.com/hedon954/lumen-pdf/commit/a475e2b639028c24aa9e426a34a253afb8bb948d)，[40576b0](https://github.com/hedon954/lumen-pdf/commit/40576b0bf8a641e6c6178fae89a8f2663a227af4)）。

### 修复

- 恢复划线合并语义，分离划线和笔记动作，并同步侧栏滚动和精确追加笔记（[7d5c4a0](https://github.com/hedon954/lumen-pdf/commit/7d5c4a08c6ffafcd8c15cb2ef0752f188c82cd40)，[2e271f5](https://github.com/hedon954/lumen-pdf/commit/2e271f52b55afe059c263a8492f8d588da7fdd26)，[fd095a6](https://github.com/hedon954/lumen-pdf/commit/fd095a6e66f44041e8148a7a08876dafaa13ebd4)）。
- 改进导读聊天窗口、内容对比度、输入框聚焦、删除按钮和 resize 热区（[6093651](https://github.com/hedon954/lumen-pdf/commit/60936515e61a8e86507ac80f4de6a64720bb606b)，[e027467](https://github.com/hedon954/lumen-pdf/commit/e0274672f268c3570ae6fb4b6f399b377b8ff1c5)，[ebd0886](https://github.com/hedon954/lumen-pdf/commit/ebd08865cc49002ed522d5a92b2acf7175353f5a)，[afc80ba](https://github.com/hedon954/lumen-pdf/commit/afc80baa54ccfe4c413eb2667b213c30f4bf15ae)）。
- Keychain 存储改为跨安装稳定，并避免重装后无意义的访问授权提示（[00af93a](https://github.com/hedon954/lumen-pdf/commit/00af93ae4026bf74e480ec3f591be31e6952e68c)，[8056757](https://github.com/hedon954/lumen-pdf/commit/80567574cc1eebd06cb23a3ef4da76775f542936)）。

### 工程与文档

- 更新 README、阅读上下文文档和提交信息规范，并发布 1.0.12 版本号（[131493a](https://github.com/hedon954/lumen-pdf/commit/131493ab64c17ec86d628fc15d14f1e628b0a43d)，[a685722](https://github.com/hedon954/lumen-pdf/commit/a685722942886ad7afd9e4f39206c96c3278f2bf)，[fbff3b6](https://github.com/hedon954/lumen-pdf/commit/fbff3b6cdd1d0870b5ddb3e13b87c2822bfaedd4)，[350f687](https://github.com/hedon954/lumen-pdf/commit/350f6873468208cccedb0e07e135da72b5ebc60d)）。

---
## [1.0.11](https://github.com/hedon954/lumen-pdf/compare/v1.0.10..v1.0.11) - 2026-07-01

### 主要变化

- 解释浮窗支持更稳的尺寸约束、聚焦提示、语言提示词模板和提交流程（[c991aa6](https://github.com/hedon954/lumen-pdf/commit/c991aa6b219baf7876e4944db75ecde203680531)，[a39e2e9](https://github.com/hedon954/lumen-pdf/commit/a39e2e9c9fad843e356925a6a11f4f4e3ab7a8c0)，[d739bd6](https://github.com/hedon954/lumen-pdf/commit/d739bd696a0c72c36b6ff3fe5d87491860652191)，[781be42](https://github.com/hedon954/lumen-pdf/commit/781be42f6e3f0b741505dc09871a1452c2c45106)，[6824c27](https://github.com/hedon954/lumen-pdf/commit/6824c27e5650c08c1716362d15d55703eb21087d)）。

### 修复

- 修复语言提示词切换，并同步目标语言与范围翻译缓存，避免跨语言或跨范围复用错误结果（[d15d56e](https://github.com/hedon954/lumen-pdf/commit/d15d56e737cb2292a37f097e931455a6a1f87513)，[8dda856](https://github.com/hedon954/lumen-pdf/commit/8dda8567ce6c9a2936ddb174f4fd3154f79c11c3)）。

### 工程与文档

- 汇总 v1.0.11 PR，记录动态窗口尺寸控制和解释流程调整（[8922340](https://github.com/hedon954/lumen-pdf/commit/8922340845d901948c0427066d3c25e7ac88c63d)，[9252f4b](https://github.com/hedon954/lumen-pdf/commit/9252f4b51a3674c085807fe987fb147e09a984f3)）。

---
## [1.0.10](https://github.com/hedon954/lumen-pdf/compare/v1.0.9..v1.0.10) - 2026-06-25

### 主要变化

- 打磨翻译/解释浮窗尺寸和 README，使本地升级、阅读浮窗和笔记体验更清楚（[6e1be22](https://github.com/hedon954/lumen-pdf/commit/6e1be222511fc3739cf2aaddebb1464a549b23f6)，[2934d53](https://github.com/hedon954/lumen-pdf/commit/2934d531a66cc05b1196ea3cc59d529110358466)）。

### 文档

- 简化 README，保留产品入口和关键使用说明（[383e7b1](https://github.com/hedon954/lumen-pdf/commit/383e7b14fc34968fafba210af0164b6bd511bedd)）。

---
## [1.0.9](https://github.com/hedon954/lumen-pdf/compare/v1.0.8..v1.0.9) - 2026-06-25

### 主要变化

- 解释体验升级为可流式输出、可配置提示词并支持 Markdown 渲染，逐步切换到 Textual 渲染栈（[58a1f91](https://github.com/hedon954/lumen-pdf/commit/58a1f91564f47a29ec7694f1beaf26aad57f1d0b)，[a6678e4](https://github.com/hedon954/lumen-pdf/commit/a6678e41408908c9dffde6508f7d0c7edd3e6a1e)，[d8135c6](https://github.com/hedon954/lumen-pdf/commit/d8135c61969dbea1d54b3d105f5675717a081800)，[dec4786](https://github.com/hedon954/lumen-pdf/commit/dec4786d7e59919d219093ac42d755eaa31e2a98)，[4d30090](https://github.com/hedon954/lumen-pdf/commit/4d300907478ba4efe8f3170cd5635eed0e54de69)）。
- 发布本地升级和笔记打磨版本，并对齐 Textual 的部署目标要求（[95ff230](https://github.com/hedon954/lumen-pdf/commit/95ff230b0754225f4a40f8f7a6f666f844f1e0ad)，[bb8255b](https://github.com/hedon954/lumen-pdf/commit/bb8255b20c5a06c7338c96417a0949963f058ae2)）。

### 修复

- 保留解释 Markdown 间距，并继续优化翻译浮窗尺寸（[ece0e6c](https://github.com/hedon954/lumen-pdf/commit/ece0e6c08e9b4dd43128058e938a916636790598)，[51ae378](https://github.com/hedon954/lumen-pdf/commit/51ae3784a02e245bc6ebf3bde5f8626a13871147)）。

---
## [1.0.8](https://github.com/hedon954/lumen-pdf/compare/v1.0.7..v1.0.8) - 2026-06-08

### 修复

- 修复原生高亮颜色、开关、持久化和已保存词汇识别，解决重开 PDF 后高亮恢复和词汇去重问题（[aa3679a](https://github.com/hedon954/lumen-pdf/commit/aa3679ad4e6d0f99c2730f9c9b76cd1edc0836a7)，[102d083](https://github.com/hedon954/lumen-pdf/commit/102d083728950d67f0c72a76a4cbcfe3962bedf5)）。

---
## [1.0.7](https://github.com/hedon954/lumen-pdf/compare/v1.0.6..v1.0.7) - 2026-06-08

### 修复

- 高亮标注改用 macOS 原生 PDF markup 语义，改善和 Preview 的显示一致性（[12edb5e](https://github.com/hedon954/lumen-pdf/commit/12edb5edc0a0705c4bddcf330b5d82651b1ffd31)）。

---
## [1.0.6](https://github.com/hedon954/lumen-pdf/compare/v1.0.5..v1.0.6) - 2026-06-08

### 主要变化

- 单词音标接入免费 Dictionary API，为单词翻译补充更可靠的美式 IPA 来源（[3efc761](https://github.com/hedon954/lumen-pdf/commit/3efc76160572a0b1f0ecd3d7c852a9a3b827b7ec)，[e0eef29](https://github.com/hedon954/lumen-pdf/commit/e0eef29abf2081cc9e329db6e77fc4941745ee05)，[f5e3ac8](https://github.com/hedon954/lumen-pdf/commit/f5e3ac8ef96b7c4470e025c1329557a7acfde0e3)）。

---
## [1.0.5](https://github.com/hedon954/lumen-pdf/compare/v1.0.4..v1.0.5) - 2026-05-06

### 主要变化

- 在 v1.0.4 的流式翻译基础上，细化句子流式输出和结构分析，帮助用户理解长句翻译过程（[a61e6ce](https://github.com/hedon954/lumen-pdf/commit/a61e6ce38091f94a24626a21d8fd3e26f399e672)）。

### 文档

- 增加 v1.0.4 流式翻译 PRD/TDD，为后续句子流式 refinement 提供设计上下文（[c664dcc](https://github.com/hedon954/lumen-pdf/commit/c664dcccaed86705a9f016384351b5157177e94d)）。

---
## [1.0.4](https://github.com/hedon954/lumen-pdf/compare/v1.0.3..v1.0.4) - 2026-05-06

### 主要变化

- 实现单词和句子翻译的流式输出，让翻译结果可以更早呈现在气泡中（[1c8c868](https://github.com/hedon954/lumen-pdf/commit/1c8c8683cdee67494db479deb666f370691f128c)）。

### 工程

- 复用翻译器 HTTP client，并更新相关文档，减少连接开销和重复实现（[3d196e5](https://github.com/hedon954/lumen-pdf/commit/3d196e55a5abec626b45584ad6ccedd3598c782c)）。

---
## [1.0.3](https://github.com/hedon954/lumen-pdf/compare/v1.0.2..v1.0.3) - 2026-03-31

### 主要变化

- 增加划线笔记合并和撤销支持，让重叠选区可以合并为一条更稳定的笔记记录（[7f7195a](https://github.com/hedon954/lumen-pdf/commit/7f7195a0a1f835b1cd2228a650b705b8866c4167)）。
- 增加数据库 schema 迁移指南，优化划线颜色，并支持将句子翻译保存到笔记（[fae8d6d](https://github.com/hedon954/lumen-pdf/commit/fae8d6d8f2b6442ae095c04b778c7fdaad9668d9)）。

### 修复

- 持续调校划线颜色和开关逻辑，使划线笔记更易识别，也能点击同一选区取消（[fcb261a](https://github.com/hedon954/lumen-pdf/commit/fcb261ab60eac22b9fe460a84d136a56f145013e)，[fc6ae1e](https://github.com/hedon954/lumen-pdf/commit/fc6ae1e17da5cadb4d785ca2a48ccf8a7e86bc42)，[c3c2989](https://github.com/hedon954/lumen-pdf/commit/c3c29892aedbc3741906ce66a2dfb7729a1d047b)，[dc5dd89](https://github.com/hedon954/lumen-pdf/commit/dc5dd89922402f33bb302750d04751629dadc6f4)）。

---
## [1.0.2](https://github.com/hedon954/lumen-pdf/compare/v1.0.1..v1.0.2) - 2026-03-30

### 主要变化

- 增加笔记、句子翻译和多项阅读体验优化，包括 LLM 错误展示、PDF annotation 持久化、划线笔记和句子翻译模式（[5bcf1fa](https://github.com/hedon954/lumen-pdf/commit/5bcf1fa01413ae1076f41c2a59a59efbfb86d864)）。

---
## [1.0.1](https://github.com/hedon954/lumen-pdf/compare/v1.0.0..v1.0.1) - 2026-03-29

### 工程

- 更新应用图标并重新生成 Xcode 项目引用，为后续正式打包准备资源（[6e85b14](https://github.com/hedon954/lumen-pdf/commit/6e85b143b068f6612324220abc26c403082f71d7)）。

---
## [1.0.0] - 2026-03-27

### 主要变化

- 初始化项目并实现 Rust DDD 后端、SwiftUI/PDFKit 前端和 UniFFI 桥接的 MVP（[f375e05](https://github.com/hedon954/lumen-pdf/commit/f375e0513c9fa2106f262c5be38805aa2b8073fa)，[7632b8e](https://github.com/hedon954/lumen-pdf/commit/7632b8eab0a6c64c9657d92723fb4c0d60a20910)，[54ca7ca](https://github.com/hedon954/lumen-pdf/commit/54ca7ca1454236851d89fb4296d1338ff9aae2b3)，[a8e3170](https://github.com/hedon954/lumen-pdf/commit/a8e31700154ea6d7cbdbf8921f838dda0564cf8b)）。
- 完成早期 PDF 阅读、选区操作、词汇管理、上下文句子翻译、标注、阅读位置持久化和 LLM 热更新能力（[0b758e2](https://github.com/hedon954/lumen-pdf/commit/0b758e2faf815c2cedf37c8543e7f2bf08f190c6)，[44d03c3](https://github.com/hedon954/lumen-pdf/commit/44d03c3eef44a2b8fa85f5ff641a81df98a09bbd)，[1083c30](https://github.com/hedon954/lumen-pdf/commit/1083c3055efb498ca4a8cd7c9be81260c080d630)，[3aa9776](https://github.com/hedon954/lumen-pdf/commit/3aa9776a6aca5c524903bcbd3a9128402eabfded)，[8c50cff](https://github.com/hedon954/lumen-pdf/commit/8c50cff6549bd4ba735c1cce729e7a1fec9cd26d)）。
- 增加 DMG 打包、应用图标、CI 发布流程和 pre-commit 基础设施，并将项目从 ReflectPDF 重命名为 LumenPDF（[03a9cb6](https://github.com/hedon954/lumen-pdf/commit/03a9cb67b6b232df5fa3c0a6db860546acd9d4d3)，[78808ea](https://github.com/hedon954/lumen-pdf/commit/78808ea044bc432acc0e4e122d7ab755804ac4eb)，[9d977a7](https://github.com/hedon954/lumen-pdf/commit/9d977a784739897e0b791daadb729f943905aaff)，[350b648](https://github.com/hedon954/lumen-pdf/commit/350b648a5fc03da450608a4214eb66de7654de48)，[76ef48f](https://github.com/hedon954/lumen-pdf/commit/76ef48f220d59517f19d0eca8600e360785b27c6)）。

### 修复

- 修复 Rust dylib 打包、翻译错误状态刷新、Gatekeeper 说明和 CI 打包细节，保证早期 DMG 能在其他机器上运行并输出可调试日志（[68207dd](https://github.com/hedon954/lumen-pdf/commit/68207dd2e3eba6a67cb05ef818c4855a7a002354)，[7370f0f](https://github.com/hedon954/lumen-pdf/commit/7370f0f0033305a640084248a342693b3c309c9e)，[5b966a4](https://github.com/hedon954/lumen-pdf/commit/5b966a4bb9660e239061ee858e46a626f2758c53)，[a114225](https://github.com/hedon954/lumen-pdf/commit/a1142257994bea666be0ba6a416963bc4f5129a3)）。
