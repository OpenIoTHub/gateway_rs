use crate::models::decode_unverified_token;
use crate::services::server_session::ServerSession;
use anyhow::Result;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

#[derive(Clone)]
pub struct GatewayManager {
    sessions: Arc<RwLock<HashMap<String, Arc<ServerSession>>>>,
}

impl Default for GatewayManager {
    fn default() -> Self {
        Self::new()
    }
}

impl GatewayManager {
    pub fn new() -> Self {
        Self {
            sessions: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub async fn logged(&self) -> bool {
        let sessions = self.sessions.read().await;
        !sessions.is_empty()
    }

    pub async fn add_server(&self, token: &str) -> Result<()> {
        let token_model = decode_unverified_token(token)?;
        let run_id = token_model.run_id.clone();

        {
            let sessions = self.sessions.read().await;
            if sessions.contains_key(&run_id) {
                anyhow::bail!("runId {} already exists", run_id);
            }
        }

        let session = Arc::new(ServerSession::new(token.to_string(), token_model));

        {
            let mut sessions = self.sessions.write().await;
            sessions.insert(run_id.clone(), session.clone());
        }

        session.start().await;
        Ok(())
    }

    pub async fn del_server(&self, run_id: &str) -> Result<()> {
        let mut sessions = self.sessions.write().await;
        match sessions.remove(run_id) {
            Some(session) => {
                session.stop().await;
                Ok(())
            }
            None => anyhow::bail!("gateway uuid: {} not found", run_id),
        }
    }

    pub async fn get_login_info(&self) -> Result<(String, String)> {
        let sessions = self.sessions.read().await;
        if let Some((key, sess)) = sessions.iter().next() {
            Ok((key.clone(), sess.host().to_string()))
        } else {
            anyhow::bail!("not logged in")
        }
    }
}

static GATEWAY_MANAGER: std::sync::OnceLock<GatewayManager> = std::sync::OnceLock::new();

pub fn get_gateway_manager() -> &'static GatewayManager {
    GATEWAY_MANAGER.get_or_init(GatewayManager::new)
}
