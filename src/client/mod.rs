pub mod grpc_server;
pub mod http_server;
pub mod mdns_register;

use crate::tasks;
use futures::FutureExt;

pub async fn run() {
    let result = std::panic::AssertUnwindSafe(start())
        .catch_unwind()
        .await;
    if let Err(e) = result {
        tracing::error!("gateway-rs panic: {:?}", e);
    }
}

async fn start() {
    tasks::run_tasks().await;
    let http_handle = tokio::spawn(http_server::start_http());
    let grpc_handle = tokio::spawn(grpc_server::start_grpc());

    tokio::select! {
        r = http_handle => {
            if let Err(e) = r {
                tracing::error!("HTTP server error: {}", e);
            }
        }
        r = grpc_handle => {
            if let Err(e) = r {
                tracing::error!("gRPC server error: {}", e);
            }
        }
    }
}
