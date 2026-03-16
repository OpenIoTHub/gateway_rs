use crate::config::{self, get_config};
use crate::models::decode_unverified_token;
use crate::services::gateway_manager::get_gateway_manager;
use std::sync::atomic::AtomicBool;
use tonic::{Request, Response, Status};

pub mod pb {
    tonic::include_proto!("pb");
}

use pb::gateway_login_manager_server::{GatewayLoginManager, GatewayLoginManagerServer};
use pb::{LoginResponse, Token};

pub static IS_LIBRARY: AtomicBool = AtomicBool::new(true);

pub const GRPC_PORT: u16 = 55443;

#[derive(Default)]
pub struct LoginManagerService;

#[tonic::async_trait]
impl GatewayLoginManager for LoginManagerService {
    async fn check_gateway_login_status(
        &self,
        _request: Request<()>,
    ) -> Result<Response<LoginResponse>, Status> {
        let logged = get_gateway_manager().logged().await;
        Ok(Response::new(LoginResponse {
            code: 0,
            message: "gateway login status".to_string(),
            login_status: logged,
        }))
    }

    async fn login_server_by_token(
        &self,
        request: Request<Token>,
    ) -> Result<Response<LoginResponse>, Status> {
        let manager = get_gateway_manager();
        let is_library = IS_LIBRARY.load(std::sync::atomic::Ordering::Relaxed);

        if manager.logged().await && !is_library {
            return Ok(Response::new(LoginResponse {
                code: 1,
                message: "gateway already logged in".to_string(),
                login_status: true,
            }));
        }

        let token_value = request.into_inner().value;
        let token_model = match decode_unverified_token(&token_value) {
            Ok(t) => t,
            Err(e) => {
                return Ok(Response::new(LoginResponse {
                    code: 1,
                    message: format!("token error: {}", e),
                    login_status: manager.logged().await,
                }));
            }
        };

        if let Err(e) = manager.add_server(&token_value).await {
            return Ok(Response::new(LoginResponse {
                code: 1,
                message: e.to_string(),
                login_status: manager.logged().await,
            }));
        }

        // Save token to config
        {
            let mut cfg = get_config().write().await;
            cfg.loginwithtokenmap
                .insert(token_model.run_id.clone(), token_value);
            let config_path = config::default_config_file_path();
            if let Err(e) = config::write_config_file(&cfg, &config_path) {
                tracing::error!("save config failed: {}", e);
            }
        }

        Ok(Response::new(LoginResponse {
            code: 0,
            message: "login success!".to_string(),
            login_status: true,
        }))
    }
}

const FILE_DESCRIPTOR_SET: &[u8] =
    tonic::include_file_descriptor_set!("gateway_descriptor");

pub async fn start_grpc() {
    use crate::client::mdns_register;

    let addr = format!("0.0.0.0:{}", GRPC_PORT).parse().unwrap();
    let service = LoginManagerService::default();

    tracing::info!("gRPC listening on port: {}", GRPC_PORT);

    tokio::spawn(mdns_register::register_gateway_mdns(GRPC_PORT));

    let reflection_service = tonic_reflection::server::Builder::configure()
        .register_encoded_file_descriptor_set(FILE_DESCRIPTOR_SET)
        .build_v1()
        .expect("failed to build gRPC reflection service");

    let server = tonic::transport::Server::builder()
        .add_service(reflection_service)
        .add_service(GatewayLoginManagerServer::new(service))
        .serve(addr);

    if let Err(e) = server.await {
        tracing::error!("gRPC server failed: {}", e);
    }
}
