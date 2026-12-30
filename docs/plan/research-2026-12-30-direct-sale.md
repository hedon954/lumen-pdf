# LumenPDF 首次发售调研

**评审提案 · 2026-12-30**　面向中国大陆个人开发者，按没有微信或支付宝商户号的条件评估。仅依据公开文档和仓库，未登录商家后台，未发起收款。

建议先试 **官网分发一个 DMG，爱发电一次性数字商品交付预签名激活码，Mac 本机验签**。只需维护少量码库存和售后记录。平台处理订单，应用不接触支付凭证，不要求 LumenPDF 账号。先验证能否按 ¥9.90 卖出、交付并找回同一枚码，再投入客户端开发。

**上线条件**。三项实测均通过才采用平台自动发码。若不能完成定价、收款或补发，先不开放购买，不能让用户进入没有付款出口的倒计时。

另见[用户体验与验收](../prd/prd-2026-12-30-direct-sale.md)和[实现边界与发布检查](../tdd/tdd-2026-12-30-direct-sale.md)。

## 先验证哪条路能收钱

| 路径 | 已核实的条件 | 对这款应用的影响 |
| --- | --- | --- |
| 爱发电数字商品 | [创作者指南第 3、7 节](https://guide.afdian.com/creator/creator-level-up)列出数字商品、限量、随机分发激活码和逐行发码。[入驻说明](https://guide.afdian.com/new/for-new-creators)提供注册后申请创作者的入口。 | 首选试验。选一次性商品，先验证能否限制一单一份、关闭折扣并按码数限量。平台能代发码，团队可免常驻后端。**个人卖软件授权能否过审、精确定价、码长和订单追溯仍待实测**。 |
| 面包多 Pay 接口 | [官网](https://p.mbd.pub/)列出个人使用和费率。[开通说明](https://doc.mbd.pub/fu-wu-kai-tong)要求审核、开通闪电结算并申请支付渠道。[无代码接入](https://doc.mbd.pub/learn_more/wu-dai-ma-jie-ru)明确限 MVP 测试。 | 备选。[支付宝接口](https://doc.mbd.pub/api/zhi-fu-bao-zhi-fu)标注移动网页适用，需实测 Mac 到手机再回 Mac 的流程。还要自管查单、交付和支持。网页跳转或付款后展示固定文本不能证明一单一码。 |
| 微信支付 Native 直连 | [接入准备 §4.2](https://pay.wechatpay.cn/doc/v3/merchant/4015614538)列明个体工商户、企业等支持主体及商户号、权限要求，未列普通自然人。 | 当前不把个人收款码当作 Native 接口。以后取得相应资质且单量值得维护订单服务时重评。 |
| Lemon Squeezy | [公开基础费率](https://www.lemonsqueezy.com/pricing)为 5% 加 US$0.50，另有可能的附加费用。[激活 API](https://docs.lemonsqueezy.com/api/license-api/activate-license-key)需联网。 | 每单固定美元费用对 ¥9.90 产品影响较大，首版不接。未假定现有主体能开户或提现。 |
| Mac App Store | [审核指南 §3.1.1](https://developer.apple.com/app-store/review/guidelines/#in-app-purchase)允许非订阅应用以零价非消耗型内购提供限时试用，再购买完整解锁。另有 [§2.4.5](https://developer.apple.com/app-store/review/guidelines/#hardware-compatibility) 沙盒与商店更新要求。 | 可由 Apple 处理交易。需考虑容器数据迁移、StoreKit 恢复购买和停用自更新。国区可选价格点需单独核实，不混入此次独立分发。 |

### 单笔能留下多少

- 爱发电[创作者 FAQ](https://guide.afdian.com/faq/faq-for-creators)写的是**赞助**扣 6%。若数字商品同费，每单约余 ¥9.31，100 单按总额估算 ¥930.60。数字商品费率、提现和舍入须看订单实账。
- 面包多 **Pay** [费率说明](https://doc.mbd.pub/untitled)为每笔 2% 加 ¥0.10。按 ¥9.90 估算每单约余 ¥9.60，100 单按总额估算 ¥960.20。与上一情景仅差 ¥29.60，起步阶段不值得仅为此新建支付后端。
- 上面只扣渠道费。退款、税费、售后工时与 [Apple Developer Program 年费](https://developer.apple.com/cn/programs/enroll/)另计。Apple 列价 US$99/年，以当地注册页为准，已有有效会员时无需为此应用另购一份。

## 最小验证，先在后台做

| 验证 | 操作及保留的证据 | 不通过时 |
| --- | --- | --- |
| 准入和价格 | 用个人身份核对软件授权类目、实名与结算要求，建立未公开的单次商品草稿。核对结账总额恰为 ¥9.90，无续订、无强制邮寄。 | 不能按条件出售则停在草稿，改评面包多 Pay。不要改成按月赞助或偷偷变更定价。 |
| 码能否交付 | 获准测试时用两枚等长测试码，分别覆盖桌面浏览器、手机付款和复制回 Mac。核对整行长度、大小写、符号、换行、两单不同码、刷新不重复扣库存、最后一枚售罄即停售。 | 截断、一码多发或超卖都暂停。先核对平台能力，不能靠换行拆码。 |
| 订单与售后 | 用同一购买身份取回原消息，核对商家能否把订单映射到原码。试验重发、退款、买家再次打开订单；记录实收、服务费和可提现日期。 | 无法重建映射时，不承诺自动恢复。转用下述可追溯交付，或先暂停发售。 |

仅在渠道允许的测试环境或获得授权的小范围实单中验证。测试码只配测试公钥。记录脱敏结果，禁止把可用码、支付截图、个人信息和密钥提交到仓库。爱发电[用户说明](https://guide.afdian.com/faq/faq-for-users)提到手机或邮箱验证，购买页要区分平台身份和应用账号，不能承诺匿名付款。

**备用交付**。若支付可用、随机发码却不能追溯，先验证能否在平台内按订单人工发码。核实已付款与未退款，在受控台账先绑定订单和码，再发给原购买身份。披露人工交付时限并限量，超出处理能力即停售。若需自动化，参见 [爱发电订单字段](https://guide.afdian.com/creator/developer)或面包多 Pay 的[通知](https://doc.mbd.pub/api/webhook-yi-bu-tong-zhi)和[查单](https://doc.mbd.pub/api/ding-dan-cha-xun)。接入条件及幂等规则见技术方案。

## 为什么选离线买断

| 方法 | 换机、退款与运行成本 |
| --- | --- |
| 预签名码，本机验证 | 同一用户换机重贴即可，无账号、无联网续期。代价是无法阻止分享，已发码退款后也不能保证立即失效。建议首版接受。 |
| 设备绑定、首次联网激活 | 可以管理设备配额，但换机要解绑，依赖服务存续，仍无法保证离线即时撤销。暂不采用。 |
| 周期性在线检查 | 有利于退款后停权，但网络、平台或服务中断会影响已买断用户。与长期离线使用冲突。 |

## 仓库里决定分发路径的细节

1. [现有发布](https://github.com/hedon954/lumen-pdf/releases/tag/v1.0.43)已经分发 DMG。[更新器](../../lumen-pdf-core/src/domain/update/service.rs)遍历发布列表选最高稳定版。只换官网入口或取消 GitHub 的 Latest 标记都不足以隔离旧用户。建议为新渠道隔离发布源，旧安装主动选择迁移。
2. [打包脚本](../../scripts/package-dmg.sh)默认 ad-hoc，复用组装和 DMG 缓存时看二进制与动态库的摘要。只切换证书不能保证重新签名。[签名说明](../code-signing.md)也记录了现有数据库、偏好和沙盒迁移限制。独立分发按 [Apple 对比](https://developer.apple.com/macos/distribution/)选择 Developer ID 与公证。
3. [README](../../README.md)标注 MIT，但本次核对的 [源码根目录](https://github.com/hedon954/lumen-pdf/tree/3295958bfaf1ef91d9b79a4a70796cc40d6d6d34)没有对应的 LICENSE 文件。发售前核对历史授权、贡献与依赖声明，明确源码许可、官方安装包使用条款和售后范围。可参考 [GitHub 许可说明](https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/customizing-your-repository/licensing-a-repository)。本提案不变更许可或旧版获取方式。

## 请评审的决定

1. 是否接受第三方收银台、原订单补发和离线码不可即时撤销的取舍？
2. 是否接受旧安装留在原更新源，新用户和主动迁移者共用一个官方安装包？
3. 是否确认到期仅可取回已有资料，并接受后文规定的编辑收尾边界？

上述决定通过后，先做支付与签名的可行性验证。任一项未通过，现有版本继续可用，不开启倒计时。
