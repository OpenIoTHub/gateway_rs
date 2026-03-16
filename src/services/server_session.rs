use crate::models::TokenClaims;
use crate::netservice::handle;
use crate::netservice::login;
use std::sync::Arc;
use tokio::sync::Notify;

pub struct ServerSession {
    token: String,
    token_model: TokenClaims,
    quit: Notify,
    session_active: Arc<std::sync::atomic::AtomicBool>,
}

impl ServerSession {
    pub fn new(token: String, token_model: TokenClaims) -> Self {
        Self {
            token,
            token_model,
            quit: Notify::new(),
            session_active: Arc::new(std::sync::atomic::AtomicBool::new(false)),
        }
    }

    pub fn host(&self) -> &str {
        &self.token_model.host
    }

    pub async fn start(self: &Arc<Self>) {
        let this = Arc::clone(self);
        tokio::spawn(async move {
            this.check_session_status().await;
            this.task().await;
        });
    }

    pub async fn stop(&self) {
        self.quit.notify_one();
    }

    async fn check_session_status(&self) {
        if !self
            .session_active
            .load(std::sync::atomic::Ordering::Relaxed)
        {
            tracing::info!(
                "connecting: {} @ {}",
                self.token_model.run_id,
                self.token_model.host
            );
            match login::login_server(&self.token).await {
                Ok(connection) => {
                    let token = self.token.clone();
                    let active = self.session_active.clone();
                    tokio::spawn(async move {
                        active.store(true, std::sync::atomic::Ordering::Relaxed);
                        handle::handle_yamux_session(connection, token).await;
                        active.store(false, std::sync::atomic::Ordering::Relaxed);
                    });
                }
                Err(e) => {
                    tracing::error!("login failed: {}", e);
                }
            }
        }
    }

    async fn task(&self) {
        let mut interval = tokio::time::interval(std::time::Duration::from_secs(20));

        loop {
            tokio::select! {
                _ = interval.tick() => {
                    self.check_session_status().await;
                }
                _ = self.quit.notified() => {
                    tracing::info!("session task stopped: {}", self.token_model.run_id);
                    return;
                }
            }
        }
    }
}
