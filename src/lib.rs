pub mod chans;
pub mod client;
pub mod config;
pub mod info;
pub mod io_util;
pub mod models;
pub mod netservice;
pub mod protocol;
pub mod register;
pub mod services;
pub mod tasks;
pub mod utils;

use std::sync::atomic::AtomicU16;

pub static IPV6_LISTEN_PORT: AtomicU16 = AtomicU16::new(0);

pub async fn run() {
    client::run().await;
}
