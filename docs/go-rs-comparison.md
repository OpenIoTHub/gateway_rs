# Go 版与 Rust 版功能对照表

本文档提供 `gateway-go` 与 `gateway_rs` 的功能实现状态对照。

---

## 核心网络协议

| 功能 | Go | Rust | 说明 |
|------|:--:|:----:|------|
| TCP 转发 | ✅ | ✅ | 完全实现 |
| TLS (STCP) 转发 | ✅ | ✅ | 完全实现 |
| UDP 转发 | ✅ | ✅ | 完全实现 |
| WebSocket (WS) | ✅ | ✅ | 完全实现 |
| WebSocket Secure (WSS) | ✅ | ✅ | 完全实现 |
| SSH 代理 | ✅ | ✅ | feature-gated (`ssh`) |
| 串口转发（基础） | ✅ | ✅ | feature-gated (`serial`)，仅 port_name + baud_rate |
| 串口转发（完整参数） | ✅ | ❌ | 缺少 data_bits / stop_bits / parity_mode |
| P2P / KCP 打洞 | ✅ | ❌ | 仅打印 warn 日志 |
| 多播 UDP | ✅ | ✅ | 完全实现 |

## 多路复用与会话管理

| 功能 | Go | Rust | 说明 |
|------|:--:|:----:|------|
| yamux 多路复用 | ✅ | ✅ | wire-compatible |
| 子会话 (NewSubSession) | ✅ | ✅ | 完全实现 |
| 工作连接 (WorkConn) | ✅ | ✅ | 完全实现 |
| Ping/Pong 心跳 | ✅ | ✅ | 完全实现 |

## 服务发现与网络工具

| 功能 | Go | Rust | 说明 |
|------|:--:|:----:|------|
| mDNS 浏览/查询 | ✅ | ✅ | 完全实现 |
| mDNS 网关注册 | ✅ | ✅ | 完全实现（含所有 TXT 属性） |
| 端口扫描 | ✅ | ✅ | 可优化并发控制 |
| 系统状态获取 | ✅ | ✅ | sysinfo 不暴露 buffers/cached（写 0） |
| Docker 容器发现 | ✅ | ✅ | feature-gated (`docker`) |
| 状态检测 (CheckStatus) | ✅ | ✅ | 支持 tcp/udp/tls |
| IPv6 直连 | ✅ | ✅ | 已加 token 验证（Go 版无） |
| GetMyUDPPublicAddr | ❌ | ❌ | 协议已定义，两版均未实现 |

## 虚拟网络接口

| 功能 | Go | Rust | 说明 |
|------|:--:|:----:|------|
| TUN 设备 | ✅ | ✅ | feature-gated (`tuntap`)，IP 硬编码 |
| TAP 设备 | ✅ | ✅ | feature-gated (`tuntap`)，IP 硬编码 |
| TUN/TAP IP 动态配置 | ✅ | ❌ | Go 从 config 解析 IP |
| 多平台 TUN/TAP 命令 | ✅ | ⚠️ | Go 有 linux/darwin/windows 分支，Rust 依赖 tun-rs 跨平台 |

## 配置与管理

| 功能 | Go | Rust | 说明 |
|------|:--:|:----:|------|
| YAML 配置文件 | ✅ | ✅ | 兼容相同格式 |
| CLI 参数 | ✅ | ✅ | clap derive |
| 环境变量配置 | ✅ | ✅ | `GatewayConfigFilePath`、`GatewayLoginToken` |
| 自动注册 (AutoSetup) | ✅ | ✅ | gRPC 调用 PublicAPI |
| QR Code 显示 | ✅ | ✅ | 终端 ASCII QR 码 |
| DeleteGatewayJwt | ❌ | ✅ | **Rust 版更完善**：删除 token + 断开会话 + 保存配置 |
| 全局 config 路径 | ✅ | ✅ | 全局 OnceLock + RwLock |
| 日志到文件 | ✅ | ✅ | tracing-appender |
| 日志 stdout 开关 | ✅ | ✅ | LogConfig.enablestdout |

## 对外接口

| 功能 | Go | Rust | 说明 |
|------|:--:|:----:|------|
| gRPC 服务 | ✅ | ✅ | tonic |
| gRPC Reflection | ✅ | ✅ | tonic-reflection |
| HTTP 服务 | ✅ | ✅ | axum |
| HTTP QR 页面 | ✅ | ✅ | HTML 渲染 |

## 构建与部署

| 功能 | Go | Rust | 说明 |
|------|:--:|:----:|------|
| 构建时版本注入 | ✅ | ✅ | build.rs 注入 GIT_COMMIT / BUILD_DATE |
| Dockerfile | ✅ | ✅ | 多阶段构建 |
| systemd service | ✅ | ✅ | `systemd/gateway-rs.service` |
| CI/CD workflows | ✅ | ❌ | 需新建 GitHub Actions |
| GoReleaser / 多平台发布 | ✅ | ❌ | 需配置 cross + release workflow |
| Android AAR | ✅ | ❌ | 需 cargo-ndk + JNI 或 uniffi |
| iOS xcframework | ✅ | ❌ | 需 cargo-lipo + C FFI |
| Snap 包 | ✅ | ❌ | 需 snapcraft 配置 |
| deb/rpm 包 | ✅ | ❌ | 可用 cargo-deb / cargo-rpm |

## Rust 版独有优势

| 项目 | 说明 |
|------|------|
| DeleteGatewayJwt 完整实现 | Go 版为空 TODO，Rust 版完整处理 |
| IPv6 token 验证 | Go 版传空 token，Rust 版提取并验证 |
| Feature 条件编译 | docker / ssh / serial / tuntap 可选编译，减小二进制体积 |
| Clippy 零警告 | 代码质量经过 clippy --all-features 检查 |
| 类型安全的消息分发 | Rust enum 替代 Go 的 string switch |
