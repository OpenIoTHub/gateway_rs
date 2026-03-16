use crate::services::gateway_manager::get_gateway_manager;
use crate::utils::qr;
use axum::http::StatusCode;
use axum::response::{Html, IntoResponse, Response};

pub async fn index_handler() -> Html<&'static str> {
    Html(INDEX_HTML)
}

pub async fn display_qr_handler() -> Response {
    let manager = get_gateway_manager();

    if !manager.logged().await {
        return (StatusCode::OK, "no gateway login").into_response();
    }

    let (gateway_uuid, server_host) = match manager.get_login_info().await {
        Ok((uuid, host)) => (uuid, host),
        Err(e) => {
            return (StatusCode::OK, e.to_string()).into_response();
        }
    };

    let qr_result = if server_host.is_empty() || server_host == qr::STD_HOST {
        qr::get_qr_png_by_id(&gateway_uuid)
    } else {
        qr::get_qr_png_by_id_and_host(&gateway_uuid, &server_host)
    };

    match qr_result {
        Ok(png_data) => (
            StatusCode::OK,
            [("content-type", "image/png")],
            png_data,
        )
            .into_response(),
        Err(e) => (StatusCode::OK, e.to_string()).into_response(),
    }
}

const INDEX_HTML: &str = r#"<!DOCTYPE html>
<html lang="zh">
<head>
    <meta charset="UTF-8">
    <title>OpenIoTHub gateway-rs - NAT tool for remote control</title>
    <style>
        body {
            display: flex;
            flex-direction: column;
            justify-content: center;
            align-items: center;
            min-height: 100vh;
            margin: 0;
        }
        img {
            max-width: 100%;
            height: auto;
            margin-bottom: 20px;
        }
        .tip {
            color: green;
            text-align: center;
            font-size: 1.2em;
        }
    </style>
</head>
<body>
    <img src="/DisplayQrHandler" alt="扫码添加二维码">
    <div class="tip">使用<a href="https://m.malink.cn/s/RNzqia">云亿连</a>(从应用市场搜索下载或拷贝本链接在移动端打开)扫描上述二维码添加本网关，然后添加主机，主机下面添加端口就可以访问目标端口了！<a href="https://www.bilibili.com/video/BV1Tw9pYJE4B">视频教程🌐</a><a href="https://docs.iothub.cloud/typical/index.html#casaoszimaos">文档🌐</a><a href="https://github.com/OpenIoTHub/gateway-rs">开源地址🌐</a></div>
    <div class="tip">Use <a href="https://github.com/OpenIoTHub/OpenIoTHub">OpenIoTHub</a> to scan the above QR code and add a gateway, then add host, add host's port, finally, enjoy remote control.<a href="https://github.com/OpenIoTHub/gateway-rs">HomePage🌐</a></div>
</body>
</html>"#;
