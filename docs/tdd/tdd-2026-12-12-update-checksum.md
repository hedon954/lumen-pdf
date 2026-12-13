---
version: v1.0.42
date: 2026-12-12
prd: prd/prd-2026-12-12-update-checksum.md
predecessor:
  - tdd/tdd-2026-10-13-app-update.md
  - tdd/tdd-2026-11-25-update-rate-limit.md
successor:
  - tdd/tdd-2026-12-13-update-download-route.md
---

# 检查更新使用发布信息里的校验值

## 结论

[#41](https://github.com/hedon954/lumen-pdf/issues/41) 失败在发布列表已经成功之后。列表响应里 `LumenPDF-1.0.41.dmg` 的 `digest` 是 `sha256:86aa742ceb2b7b304038a4a030a361cc30af9316a8e9bb8109210020a7db172a`，与旁边 `.dmg.sha256` 的正文相同。检查逻辑却再请求一次这个校验文件，面板上的错误就是这一次 `reqwest` 失败。浏览器下载安装包不经过这次请求。

2026-12-12 用与应用相同的 rustls 客户端、同样的跳转白名单和 `User-Agent: LumenPDF` 重放该地址：直连、`http://127.0.0.1:7890` 和 `socks5h://127.0.0.1:7890` 都返回了上述 64 位摘要。跳转落在 `release-assets.githubusercontent.com`，长度 933，白名单接受。因此不改主机白名单，也不把校验下载换成另一套 TLS。

面板只显示 `Error` 的 `Display`。`error sending request for url (…)` 是外层种类；连接、证书和「跳转被拒绝」在 `source()` 上，当前被丢掉。跳转错误的 `Display` 还会带上完整的下一跳地址，其中有短期签名，不能原样放进面板。

## 边界

Swift 的下载、本地 SHA-256 比对和 UniFFI 上的 `sha256` 字段保持不变。后续修订：磁盘映像改由 Rust 按代理再直连写入磁盘，见 [tdd-2026-12-13-update-download-route.md](tdd-2026-12-13-update-download-route.md)。本地 SHA-256 比对和 `sha256` 字段仍保留。摘要的选择在 domain。

| 模块 | 职责 |
| --- | --- |
| `asset_sha256` | 只接受 `sha256:` 加 64 位十六进制。算法名和十六进制忽略大小写，结果用小写。`sha512:`、没有前缀、长度不对，都视为没有摘要 |
| `RemoteAsset.digest` | infrastructure 把发布 JSON 的 `digest` 原样放进字段，不判断算法 |
| `UpdateDomainService::check` | 磁盘映像有可用 SHA-256 时直接写入 offer，不调用 `read_checksum`。没有时才下载 `LumenPDF-<版本>.dmg.sha256`，并继续用 `parse_checksum_body` |
| `transport_detail` | 传输失败的 `detail` 以内层原因为先，再附外层说明。任何 URL 从 `?` 起截掉。空白折叠后仍最多 400 个字符 |

只认磁盘映像那一条资源的 `digest`。`.dmg.sha256` 自己的 `digest` 是校验文件的摘要，不能当作安装包摘要。

映像地址或兜底校验地址不在官方发布资源上时，即使带有 `digest` 也不给出更新。

`scripts/package-dmg.sh` 和 Release workflow 继续上传 `.dmg.sha256`。

## 测试

`asset_sha256` 与 `check`：

- 映像 `digest` 为 `sha256:` 加 64 位十六进制时，offer 使用小写摘要，并且 `read_checksum` 返回错误也不影响这次成功。
- 映像没有 `digest`、校验文件正文有效时，offer 使用校验文件里的摘要。
- `sha512:`、裸十六进制、不足 64 位，都改走校验文件。
- 只在校验文件上带有 `sha256:` 时，不把它当成映像摘要。
- 映像地址不受信任时，结果是 `UntrustedAssetUrl`，不读取校验文件。

`transport_detail`：内层原因位于外层 `error sending request` 之前；带 `?sig=` 的地址在结果里不再保留查询串。
