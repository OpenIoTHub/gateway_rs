# 未实现功能清单

本文档记录 gateway_rs 中尚未实现的功能，以及与 Go 版本 (`gateway-go`) 之间的差异。

---

## ~~1. P2P / KCP 连接~~ ✅ 已实现

**状态**：已完成
**涉及文件**：`src/netservice/p2p.rs`、`src/netservice/handle.rs`

基于 `tokio_kcp` crate 实现了完整的 P2P/KCP 连接功能：

- `ReqNewP2PCtrlAsServer`：作为 listener，UDP 打洞后启动 KCP 监听，接受连接并建立 yamux 会话
- `ReqNewP2PCtrlAsClient`：作为 dial 方，UDP 打洞后主动发起 KCP 连接，建立 yamux 会话
- 通过云服务器 UDP API 获取外网地址
- 向对端发送 hole-punch 数据包完成 NAT 穿透
- KCP 连接建立后进行 Ping/Pong 握手
- 在 KCP 之上建立 yamux 多路复用会话
- 通过 `p2p` feature flag 控制（默认启用）

**已知限制**：

- `tokio_kcp` 不支持 FEC（前向纠错），Go 版 `kcp-go` 使用 `dataShards=10, parityShards=3`。跨语言 P2P 时可能需要匹配 FEC 配置或禁用。

---

## ~~2. 串口连接完整参数支持~~ ✅ 已实现

**状态**：已完成
**涉及文件**：`src/netservice/conn.rs`、`src/netservice/handle.rs`

`join_serial_port` 现在接收完整的 `&ConnectSerialPort` 结构体，支持所有串口参数：

- `data_bits`：5/6/7/8（默认 8）
- `stop_bits`：1/2（默认 1）
- `parity_mode`：0=None / 1=Odd / 2=Even（默认 None）

---

## ~~3. TAP/TUN IP 配置动态化~~ ✅ 已实现

**状态**：已完成
**涉及文件**：`src/netservice/service.rs`

TAP/TUN 接口现在支持从 `NewService.config` JSON 中解析 IP 地址和子网掩码：

```json
{"ip": "192.168.69.1", "mask": "255.255.255.0"}
```

当 config 为空或解析失败时，自动回退到默认值（TAP: `192.168.69.1/24`，TUN: `10.0.0.1/24`）。

---

## 4. GetMyUDPPublicAddr 消息处理

**优先级**：低（Go 版同样未实现）
**涉及文件**：`src/netservice/handle.rs`

协议层已定义 `GetMyUDPPublicAddr` 和 `RemoteNetInfo` 消息类型（`src/models.rs`），但 handle 层未匹配处理，落入 `other => tracing::warn!(...)` 分支。

**实现建议**：

- 若未来需要 P2P 打洞支持，需通过 STUN 服务器获取 UDP 公网地址并响应

---

## 5. CI/CD 自动化流水线

**优先级**：高
**涉及文件**：项目根目录（需新建 `.github/workflows/`）

Go 版拥有完整的 CI/CD：

- `test.yml`：自动测试
- `release.yml`：GoReleaser 多平台构建、Docker Hub 发布、Snapcraft 包、Android AAR、iOS xcframework
- `dockerhub-description.yml`：Docker Hub 描述同步

Rust 版无任何 CI/CD 配置。

**实现建议**：

- 添加 `test.yml`：`cargo test`、`cargo clippy`、`cargo fmt --check`
- 添加 `release.yml`：使用 `cross` 进行多平台交叉编译，`cargo-release` 或 `release-plz` 发布 crates.io
- 添加 Docker 构建推送步骤

---

## 6. 多平台构建与移动端支持

**优先级**：中

Go 版通过 gomobile 构建了 Android AAR 和 iOS xcframework。Rust 版 `lib.rs` 提供了 `pub async fn run()`，但无 C FFI 导出或 `cdylib` 构建配置。

**实现建议**：

- 在 `Cargo.toml` 中添加 `[lib] crate-type = ["cdylib", "rlib"]`
- 使用 `#[no_mangle] pub extern "C"` 导出启动函数
- 借助 `cargo-ndk` (Android) 和 `cargo-lipo` (iOS) 构建移动端库
- 使用 `uniffi` 或 `cbindgen` 生成跨语言绑定
