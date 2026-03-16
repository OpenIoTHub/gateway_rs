# 优化建议

本文档记录 gateway_rs 中可以优化的部分，包括性能、健壮性、代码质量等方面。

---

## 性能优化

### 1. scan_port 并发控制

**涉及文件**：`src/netservice/service.rs` (行 168-205)

当前实现为每个端口 spawn 一个独立的 tokio task。当扫描范围较大时（如 1-65535），会瞬间创建大量任务，对系统资源产生压力。

**当前实现**：

```rust
for port in config.start_port..=config.end_port {
    let host = config.host.clone();
    tasks.push(tokio::spawn(async move {
        // ...
    }));
}
```

**优化建议**：

使用 `futures::stream::iter(...).buffer_unordered(N)` 限制并发数（建议 256-512），避免资源耗尽：

```rust
use futures::stream::{self, StreamExt};

let results: Vec<Option<u16>> = stream::iter(config.start_port..=config.end_port)
    .map(|port| {
        let host = config.host.clone();
        async move { /* ... */ }
    })
    .buffer_unordered(256)
    .collect()
    .await;
```

### 2. listen_multicast_udp 缺少超时机制

**涉及文件**：`src/netservice/service.rs` (行 207-265)

`recv_task` 和 `send_task` 使用 `tokio::select!` 等待，无超时。若 stream 长期不断开，任务会一直运行，占用资源。

**优化建议**：

添加超时包裹：

```rust
tokio::time::timeout(Duration::from_secs(300), async {
    tokio::select! {
        _ = recv_task => {},
        _ = send_task => {},
    }
}).await;
```

### 3. mDNS 浏览查询使用 spawn_blocking

**涉及文件**：`src/netservice/service.rs` (行 88-134)

mDNS 结果接收使用 `tokio::task::spawn_blocking` 在循环中同步等待，每次 100ms 超时。这种方式会频繁创建阻塞任务。

**优化建议**：

考虑使用 `mdns-sd` 提供的异步通道或 `tokio::sync::watch` 收集结果，避免反复 spawn_blocking。

---

## 健壮性改进

### 4. P2P 未实现时 stream 未关闭

**涉及文件**：`src/netservice/handle.rs` (行 76-81)

收到 P2P 请求时仅打印 warn 日志，但未关闭 stream。客户端可能一直等待。

**修复建议**：

```rust
Message::ReqNewP2PCtrlAsServer(_) => {
    tracing::warn!("P2P as server not yet implemented");
    drop(stream);
}
```

### 5. CheckStatusRequest 后 stream 未关闭

**涉及文件**：`src/netservice/handle.rs` (行 82-91)

Go 版在发送 `CheckStatusResponse` 后显式调用 `stream.Close()`。Rust 版发送响应后函数返回，stream 被自动 drop，但如果被 move 到了 Box 中，可能存在延迟关闭。

**建议**：显式 `drop(stream)` 确保及时释放。

### 6. IPv6 token 验证失败应拒绝连接

**涉及文件**：`src/tasks.rs` (行 104-138)

当前 `ipv6_client_handle` 中 token 验证失败时仅打印 warn 日志，但仍继续建立 yamux session。这意味着任何能连接到 IPv6 端口的客户端都可以直接使用网关服务。

**修复建议**：

```rust
if let Some(ref t) = token_str {
    if models::decode_unverified_token(t).is_err() {
        tracing::warn!("IPv6 invalid token, rejecting connection");
        return; // 直接拒绝
    }
}
```

### 7. 关键异步入口缺少 panic 恢复

**涉及文件**：`src/client/mod.rs`、`src/netservice/handle.rs`

Go 版在 `HandleStream`、`HandleSession` 等关键位置使用 `defer recover()` 防止 panic 导致进程崩溃。Rust 版仅在 `client::run()` 处使用了 `catch_unwind`，未覆盖 `handle_stream_boxed`、`handle_yamux_session`。

**优化建议**：

通过 `tokio::spawn` 的 `JoinError` 统一处理或在关键入口包裹 `catch_unwind`。设置全局 panic hook 进行日志记录：

```rust
std::panic::set_hook(Box::new(|info| {
    tracing::error!("panic: {}", info);
}));
```

### 8. config 文件保存并发安全

**涉及文件**：`src/config.rs`

`save_config()` 先获取 CONFIG 读锁再获取 CONFIG_PATH 读锁，分别在两个不同的 `RwLock` 上。在高并发场景下，config 读取和路径读取之间可能存在不一致。

**优化建议**：

可考虑将 config 和 path 放入同一个 `RwLock<(GatewayConfig, String)>` 中，或在 `save_config` 中使用写锁保证原子性。

---

## 代码质量改进

### 9. Dockerfile 基础镜像版本

**涉及文件**：`Dockerfile`

当前使用 `rust:1.85-bookworm`，而 `Cargo.toml` 中 `rust-version = "1.75"`。应保持一致或使用 `rust:latest`。

**建议**：修改为 `rust:1.85-bookworm` 或按实际编译所需的最低版本。同时应增加默认配置路径参数：

```dockerfile
ENTRYPOINT ["gateway-rs", "-c", "/etc/gateway-go/gateway-go.yaml"]
```

### 10. Dockerfile feature 选择不完整

**涉及文件**：`Dockerfile`

当前 `--no-default-features --features docker` 仅启用 Docker 支持。容器内无法使用 SSH、串口、TUN/TAP。

**建议**：根据目标场景选择 features。推荐容器版本使用 `--features "docker,ssh,tuntap"`。

### 11. get_first_mac 平台支持不完整

**涉及文件**：`src/client/mdns_register.rs` (行 88-107)

仅支持 Linux / macOS（通过解析 `ifconfig` 输出）。Windows 上始终返回 `None`，fallback 为 `"unknown"`。Go 版使用 `net.Interfaces()` 跨平台获取。

**优化建议**：

- 使用 `if-addrs`（已有间接依赖）或 `mac_address` crate 实现跨平台 MAC 获取
- 避免 shell 命令解析的脆弱性

### 12. mDNS 注册时机

**涉及文件**：`src/client/mdns_register.rs` (行 7-17)

`register_gateway_mdns` 在 gRPC 服务启动时调用，此时可能尚未登录成功，`get_login_info()` 返回空的 `run_id` 和 `server_host`，导致 mDNS 注册的信息不完整。

**优化建议**：

- 登录成功后再触发 mDNS 注册
- 或支持登录后更新 mDNS 记录（mdns-sd 的 `ServiceDaemon` 支持更新）

### 13. build.rs 中的 date 命令跨平台问题

**涉及文件**：`build.rs`

`chrono_lite_build_date()` 使用 Unix `date` 命令，在 Windows 上会失败并返回 `"unknown"`。

**优化建议**：

使用 Rust 标准库 `std::time::SystemTime` 格式化日期，或在 build.rs 中添加 `chrono` 依赖。
