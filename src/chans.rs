use crate::models::Ipv6ClientHandleTask;
use std::sync::OnceLock;
use tokio::sync::mpsc;

static CLIENT_TASK_TX: OnceLock<mpsc::Sender<Ipv6ClientHandleTask>> = OnceLock::new();
static CLIENT_TASK_RX: OnceLock<tokio::sync::Mutex<mpsc::Receiver<Ipv6ClientHandleTask>>> =
    OnceLock::new();

pub fn init_channels() {
    let (tx, rx) = mpsc::channel(64);
    let _ = CLIENT_TASK_TX.set(tx);
    let _ = CLIENT_TASK_RX.set(tokio::sync::Mutex::new(rx));
}

pub fn get_client_task_tx() -> &'static mpsc::Sender<Ipv6ClientHandleTask> {
    CLIENT_TASK_TX
        .get()
        .expect("channels not initialized, call init_channels() first")
}

pub async fn recv_client_task() -> Option<Ipv6ClientHandleTask> {
    let rx = CLIENT_TASK_RX
        .get()
        .expect("channels not initialized, call init_channels() first");
    rx.lock().await.recv().await
}
