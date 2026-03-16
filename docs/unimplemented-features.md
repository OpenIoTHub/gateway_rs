# 未实现功能清单

本文档记录 gateway_rs 中尚未实现的功能，以及与 Go 版本 (`gateway-go`) 之间的差异。

---

## 1. P2P / KCP 连接

**优先级**：高
**涉及文件**：`src/netservice/handle.rs` (行 76-81)

Go 版通过 `github.com/OpenIoTHub/utils/v2/net/p2p/gateway` 实现了基于 KCP 协议的 P2P 打洞连接，包括：

- `ReqNewP2PCtrlAsServer`：作为 listener 从 UDP 打洞获取 KCP 连接
- `ReqNewP2PCtrlAsClient`：作为 dial 方式创建 KCP 连接

当前 Rust 版仅打印警告日志，且未关闭 stream（可能导致连接泄漏）：

```rust
Message::ReqNewP2PCtrlAsServer(_) => {
    tracing::warn!("P2P as server not yet implemented in Rust version");
}
Message::ReqNewP2PCtrlAsClient(_) => {
    tracing::warn!("P2P as client not yet implemented in Rust version");
}
```

**实现建议**：

- 调研 Rust 的 KCP 实现（如 `tokio-kcp`、`kcp` crate）
- 需要实现 UDP 打洞协商
- 在打洞成功后建立 yamux session 进行复用
- 打洞失败时应显式关闭 stream，避免连接挂起

---

## 2. 串口连接完整参数支持

**优先级**：中
**涉及文件**：`src/netservice/conn.rs` (行 192-201)

Go 版使用 `serial.OpenOptions(*m)` 完整消费了 `ConnectSerialPort` 的所有参数（`DataBits`、`StopBits`、`ParityMode`）。Rust 版 `models.rs` 中已定义这些字段，但 `join_serial_port` 仅使用 `port_name` 和 `baud_rate`，忽略了 `data_bits`、`stop_bits`、`parity_mode`。

当前实现：

```rust
pub async fn join_serial_port<S>(stream: S, port_name: &str, baud_rate: u32) -> Result<()> {
    let builder = tokio_serial::new(port_name, baud_rate);
    let serial = tokio_serial::SerialStream::open(&builder)?;
    // ...
}
```

**实现建议**：

- 修改 `join_serial_port` 签名，接收 `&ConnectSerialPort` 结构体
- 使用 `tokio_serial::SerialPortBuilderExt` 设置 `data_bits`、`stop_bits`、`parity`
- 将 Go 的 `ParityMode` 枚举值映射到 `tokio_serial::Parity`

---

## 3. TAP/TUN IP 配置动态化

**优先级**：中
**涉及文件**：`src/netservice/service.rs` (行 468-494)

Go 版从 `NewService.Config` 中解析 IP 地址和子网掩码，并按平台调用不同的系统命令配置接口（`ip addr` / `ifconfig` / `netsh`）。Rust 版 IP 地址固定硬编码为 `192.168.69.1/24`（TAP）和 `10.0.0.1/24`（TUN），未从配置中读取。

**实现建议**：

- 解析 `NewService.config` JSON 提取 IP 地址和子网掩码
- 使用 `tun_rs::DeviceBuilder` 的 `.ipv4(ip, mask, gateway)` 动态配置

---

## 4. GetMyUDPPublicAddr 消息处理

**优先级**：低（Go 版同样未实现）
**涉及文件**：`src/netservice/handle.rs`

协议层已定义 `GetMyUDPPublicAddr` 和 `RemoteNetInfo` 消息类型（`src/models.rs` 行 300-313），但 handle 层未匹配处理，落入 `other => tracing::warn!(...)` 分支。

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
