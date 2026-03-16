use serde::{Deserialize, Serialize};
use std::collections::HashMap;

// ======================== Gateway Config Models ========================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GatewayConfig {
    #[serde(default)]
    pub gatewayuuid: String,
    #[serde(default)]
    pub logconfig: Option<LogConfig>,
    #[serde(default = "default_http_port")]
    pub http_service_port: u16,
    #[serde(default)]
    pub loginwithtokenmap: HashMap<String, String>,
}

fn default_http_port() -> u16 {
    34323
}

impl Default for GatewayConfig {
    fn default() -> Self {
        Self {
            gatewayuuid: uuid::Uuid::new_v4().to_string(),
            logconfig: Some(LogConfig::default()),
            http_service_port: default_http_port(),
            loginwithtokenmap: HashMap::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogConfig {
    #[serde(default = "default_true")]
    pub enablestdout: bool,
    #[serde(default)]
    pub logfilepath: String,
}

fn default_true() -> bool {
    true
}

impl Default for LogConfig {
    fn default() -> Self {
        Self {
            enablestdout: true,
            logfilepath: String::new(),
        }
    }
}

// ======================== JWT Token Claims ========================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenClaims {
    #[serde(default, rename = "RunId")]
    pub run_id: String,
    #[serde(default, rename = "Host")]
    pub host: String,
    #[serde(default, rename = "TcpPort")]
    pub tcp_port: u16,
    #[serde(default, rename = "KcpPort")]
    pub kcp_port: u16,
    #[serde(default, rename = "TlsPort")]
    pub tls_port: u16,
    #[serde(default, rename = "GrpcPort")]
    pub grpc_port: u16,
    #[serde(default, rename = "UDPApiPort")]
    pub udp_api_port: u16,
    #[serde(default, rename = "KCPApiPort")]
    pub kcp_api_port: u16,
    #[serde(default, rename = "Permission")]
    pub permission: Vec<String>,
    #[serde(default, rename = "Txts")]
    pub txts: HashMap<String, String>,
}

pub fn decode_unverified_token(token_str: &str) -> anyhow::Result<TokenClaims> {
    let parts: Vec<&str> = token_str.split('.').collect();
    if parts.len() != 3 {
        anyhow::bail!("invalid JWT token format");
    }
    let payload = parts[1];
    use base64::Engine;
    let engine = base64::engine::general_purpose::URL_SAFE_NO_PAD;
    let decoded = engine.decode(payload)?;
    let claims: TokenClaims = serde_json::from_slice(&decoded)?;
    Ok(claims)
}

// ======================== IPv6 Task Model ========================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ipv6ClientHandleTask {
    #[serde(default, rename = "RunId")]
    pub run_id: String,
    #[serde(default, rename = "Ipv6AddrIp")]
    pub ipv6_addr_ip: String,
    #[serde(default, rename = "Ipv6AddrPort")]
    pub ipv6_addr_port: u16,
}

// ======================== Protocol Messages ========================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GatewayLogin {
    #[serde(rename = "Token")]
    pub token: String,
    #[serde(rename = "Os")]
    pub os: String,
    #[serde(rename = "Arch")]
    pub arch: String,
    #[serde(rename = "Version")]
    pub version: String,
    #[serde(default, rename = "DisableMuxer")]
    pub disable_muxer: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GatewayWorkConn {
    #[serde(rename = "RunId")]
    pub run_id: String,
    #[serde(rename = "Secret")]
    pub secret: String,
    #[serde(rename = "Version")]
    pub version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectTCP {
    #[serde(rename = "TargetIP")]
    pub target_ip: String,
    #[serde(rename = "TargetPort")]
    pub target_port: u16,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectSTCP {
    #[serde(rename = "TargetIP")]
    pub target_ip: String,
    #[serde(rename = "TargetPort")]
    pub target_port: u16,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectUDP {
    #[serde(rename = "TargetIP")]
    pub target_ip: String,
    #[serde(rename = "TargetPort")]
    pub target_port: u16,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectSerialPort {
    #[serde(rename = "PortName")]
    pub port_name: String,
    #[serde(default = "default_baud", rename = "BaudRate")]
    pub baud_rate: u32,
    #[serde(default = "default_data_bits", rename = "DataBits")]
    pub data_bits: u32,
    #[serde(default = "default_stop_bits", rename = "StopBits")]
    pub stop_bits: u32,
    #[serde(default, rename = "ParityMode")]
    pub parity_mode: u32,
}

fn default_baud() -> u32 {
    115200
}
fn default_data_bits() -> u32 {
    8
}
fn default_stop_bits() -> u32 {
    1
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectWs {
    #[serde(rename = "TargetUrl")]
    pub target_url: String,
    #[serde(rename = "Protocol")]
    pub protocol: String,
    #[serde(rename = "Origin")]
    pub origin: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectWss {
    #[serde(rename = "TargetUrl")]
    pub target_url: String,
    #[serde(rename = "Protocol")]
    pub protocol: String,
    #[serde(rename = "Origin")]
    pub origin: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectSSH {
    #[serde(rename = "TargetIP")]
    pub target_ip: String,
    #[serde(rename = "TargetPort")]
    pub target_port: u16,
    #[serde(rename = "UserName")]
    pub user_name: String,
    #[serde(rename = "PassWord")]
    pub pass_word: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewSubSession {}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewService {
    #[serde(rename = "Type")]
    pub r#type: String,
    #[serde(rename = "Config")]
    pub config: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RequestNewWorkConn {
    #[serde(rename = "Type")]
    pub r#type: String,
    #[serde(rename = "Config")]
    pub config: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ping {}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Pong {}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReqNewP2PCtrlAsServer {
    #[serde(rename = "IntranetIp")]
    pub intranet_ip: String,
    #[serde(rename = "IntranetPort")]
    pub intranet_port: u16,
    #[serde(rename = "ExternalIp")]
    pub external_ip: String,
    #[serde(rename = "ExternalPort")]
    pub external_port: u16,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReqNewP2PCtrlAsClient {
    #[serde(rename = "IntranetIp")]
    pub intranet_ip: String,
    #[serde(rename = "IntranetPort")]
    pub intranet_port: u16,
    #[serde(rename = "ExternalIp")]
    pub external_ip: String,
    #[serde(rename = "ExternalPort")]
    pub external_port: u16,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CheckStatusRequest {
    #[serde(rename = "Type")]
    pub r#type: String,
    #[serde(rename = "Addr")]
    pub addr: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CheckStatusResponse {
    #[serde(rename = "Code")]
    pub code: i32,
    #[serde(rename = "Message")]
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JsonResponse {
    #[serde(rename = "Code")]
    pub code: i32,
    #[serde(rename = "Msg")]
    pub msg: String,
    #[serde(rename = "Result")]
    pub result: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeleteGatewayJwt {}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenIoTHubLogin {
    #[serde(rename = "Token")]
    pub token: String,
    #[serde(rename = "Os")]
    pub os: String,
    #[serde(rename = "Arch")]
    pub arch: String,
    #[serde(rename = "Version")]
    pub version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetMyUDPPublicAddr {}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RemoteNetInfo {
    #[serde(rename = "IntranetIp")]
    pub intranet_ip: String,
    #[serde(rename = "IntranetPort")]
    pub intranet_port: u16,
    #[serde(rename = "ExternalIp")]
    pub external_ip: String,
    #[serde(rename = "ExternalPort")]
    pub external_port: u16,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OK {}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProtocolError {
    #[serde(rename = "Code")]
    pub code: i32,
    #[serde(rename = "Message")]
    pub message: String,
}

/// Matches Go's `net.UDPAddr` JSON serialization format.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetUDPAddr {
    #[serde(rename = "IP")]
    pub ip: String,
    #[serde(rename = "Port")]
    pub port: u16,
    #[serde(default, rename = "Zone")]
    pub zone: String,
}

// ======================== Protocol Message Enum ========================

#[derive(Debug)]
pub enum Message {
    GatewayLogin(GatewayLogin),
    GatewayWorkConn(GatewayWorkConn),
    OpenIoTHubLogin(OpenIoTHubLogin),
    ConnectTCP(ConnectTCP),
    ConnectSTCP(ConnectSTCP),
    ConnectUDP(ConnectUDP),
    ConnectSerialPort(ConnectSerialPort),
    ConnectWs(ConnectWs),
    ConnectWss(ConnectWss),
    ConnectSSH(ConnectSSH),
    NewSubSession(NewSubSession),
    NewService(NewService),
    RequestNewWorkConn(RequestNewWorkConn),
    Ping(Ping),
    Pong(Pong),
    ReqNewP2PCtrlAsServer(ReqNewP2PCtrlAsServer),
    ReqNewP2PCtrlAsClient(ReqNewP2PCtrlAsClient),
    CheckStatusRequest(CheckStatusRequest),
    CheckStatusResponse(CheckStatusResponse),
    JsonResponse(JsonResponse),
    DeleteGatewayJwt(DeleteGatewayJwt),
    GetMyUDPPublicAddr(GetMyUDPPublicAddr),
    RemoteNetInfo(RemoteNetInfo),
    OK(OK),
    ProtocolError(ProtocolError),
    NetUDPAddr(NetUDPAddr),
}

impl Message {
    pub fn type_string(&self) -> &'static str {
        match self {
            Self::GatewayLogin(_) => "models.GatewayLogin",
            Self::GatewayWorkConn(_) => "models.GatewayWorkConn",
            Self::OpenIoTHubLogin(_) => "models.OpenIoTHubLogin",
            Self::ConnectTCP(_) => "models.ConnectTCP",
            Self::ConnectSTCP(_) => "models.ConnectSTCP",
            Self::ConnectUDP(_) => "models.ConnectUDP",
            Self::ConnectSerialPort(_) => "models.ConnectSerialPort",
            Self::ConnectWs(_) => "models.ConnectWs",
            Self::ConnectWss(_) => "models.ConnectWss",
            Self::ConnectSSH(_) => "models.ConnectSSH",
            Self::NewSubSession(_) => "models.NewSubSession",
            Self::NewService(_) => "models.NewService",
            Self::RequestNewWorkConn(_) => "models.RequestNewWorkConn",
            Self::Ping(_) => "models.Ping",
            Self::Pong(_) => "models.Pong",
            Self::ReqNewP2PCtrlAsServer(_) => "models.ReqNewP2PCtrlAsServer",
            Self::ReqNewP2PCtrlAsClient(_) => "models.ReqNewP2PCtrlAsClient",
            Self::CheckStatusRequest(_) => "models.CheckStatusRequest",
            Self::CheckStatusResponse(_) => "models.CheckStatusResponse",
            Self::JsonResponse(_) => "models.JsonResponse",
            Self::DeleteGatewayJwt(_) => "models.DeleteGatewayJwt",
            Self::GetMyUDPPublicAddr(_) => "models.GetMyUDPPublicAddr",
            Self::RemoteNetInfo(_) => "models.RemoteNetInfo",
            Self::OK(_) => "models.OK",
            Self::ProtocolError(_) => "models.Error",
            Self::NetUDPAddr(_) => "net.UDPAddr",
        }
    }

    pub fn to_json(&self) -> serde_json::Result<Vec<u8>> {
        match self {
            Self::GatewayLogin(v) => serde_json::to_vec(v),
            Self::GatewayWorkConn(v) => serde_json::to_vec(v),
            Self::OpenIoTHubLogin(v) => serde_json::to_vec(v),
            Self::ConnectTCP(v) => serde_json::to_vec(v),
            Self::ConnectSTCP(v) => serde_json::to_vec(v),
            Self::ConnectUDP(v) => serde_json::to_vec(v),
            Self::ConnectSerialPort(v) => serde_json::to_vec(v),
            Self::ConnectWs(v) => serde_json::to_vec(v),
            Self::ConnectWss(v) => serde_json::to_vec(v),
            Self::ConnectSSH(v) => serde_json::to_vec(v),
            Self::NewSubSession(v) => serde_json::to_vec(v),
            Self::NewService(v) => serde_json::to_vec(v),
            Self::RequestNewWorkConn(v) => serde_json::to_vec(v),
            Self::Ping(v) => serde_json::to_vec(v),
            Self::Pong(v) => serde_json::to_vec(v),
            Self::ReqNewP2PCtrlAsServer(v) => serde_json::to_vec(v),
            Self::ReqNewP2PCtrlAsClient(v) => serde_json::to_vec(v),
            Self::CheckStatusRequest(v) => serde_json::to_vec(v),
            Self::CheckStatusResponse(v) => serde_json::to_vec(v),
            Self::JsonResponse(v) => serde_json::to_vec(v),
            Self::DeleteGatewayJwt(v) => serde_json::to_vec(v),
            Self::GetMyUDPPublicAddr(v) => serde_json::to_vec(v),
            Self::RemoteNetInfo(v) => serde_json::to_vec(v),
            Self::OK(v) => serde_json::to_vec(v),
            Self::ProtocolError(v) => serde_json::to_vec(v),
            Self::NetUDPAddr(v) => serde_json::to_vec(v),
        }
    }

    pub fn from_type_and_json(type_str: &str, json_bytes: &[u8]) -> anyhow::Result<Self> {
        let msg = match type_str {
            "models.GatewayLogin" => Self::GatewayLogin(serde_json::from_slice(json_bytes)?),
            "models.GatewayWorkConn" => Self::GatewayWorkConn(serde_json::from_slice(json_bytes)?),
            "models.OpenIoTHubLogin" => Self::OpenIoTHubLogin(serde_json::from_slice(json_bytes)?),
            "models.ConnectTCP" => Self::ConnectTCP(serde_json::from_slice(json_bytes)?),
            "models.ConnectSTCP" => Self::ConnectSTCP(serde_json::from_slice(json_bytes)?),
            "models.ConnectUDP" => Self::ConnectUDP(serde_json::from_slice(json_bytes)?),
            "models.ConnectSerialPort" => {
                Self::ConnectSerialPort(serde_json::from_slice(json_bytes)?)
            }
            "models.ConnectWs" => Self::ConnectWs(serde_json::from_slice(json_bytes)?),
            "models.ConnectWss" => Self::ConnectWss(serde_json::from_slice(json_bytes)?),
            "models.ConnectSSH" => Self::ConnectSSH(serde_json::from_slice(json_bytes)?),
            "models.NewSubSession" => Self::NewSubSession(serde_json::from_slice(json_bytes)?),
            "models.NewService" => Self::NewService(serde_json::from_slice(json_bytes)?),
            "models.RequestNewWorkConn" => {
                Self::RequestNewWorkConn(serde_json::from_slice(json_bytes)?)
            }
            "models.Ping" => Self::Ping(serde_json::from_slice(json_bytes)?),
            "models.Pong" => Self::Pong(serde_json::from_slice(json_bytes)?),
            "models.ReqNewP2PCtrlAsServer" => {
                Self::ReqNewP2PCtrlAsServer(serde_json::from_slice(json_bytes)?)
            }
            "models.ReqNewP2PCtrlAsClient" => {
                Self::ReqNewP2PCtrlAsClient(serde_json::from_slice(json_bytes)?)
            }
            "models.CheckStatusRequest" => {
                Self::CheckStatusRequest(serde_json::from_slice(json_bytes)?)
            }
            "models.CheckStatusResponse" => {
                Self::CheckStatusResponse(serde_json::from_slice(json_bytes)?)
            }
            "models.JsonResponse" => Self::JsonResponse(serde_json::from_slice(json_bytes)?),
            "models.DeleteGatewayJwt" => {
                Self::DeleteGatewayJwt(serde_json::from_slice(json_bytes)?)
            }
            "models.GetMyUDPPublicAddr" => {
                Self::GetMyUDPPublicAddr(serde_json::from_slice(json_bytes)?)
            }
            "models.RemoteNetInfo" => Self::RemoteNetInfo(serde_json::from_slice(json_bytes)?),
            "models.OK" => Self::OK(serde_json::from_slice(json_bytes)?),
            "models.Error" => Self::ProtocolError(serde_json::from_slice(json_bytes)?),
            "net.UDPAddr" => Self::NetUDPAddr(serde_json::from_slice(json_bytes)?),
            _ => anyhow::bail!("unsupported message type: {}", type_str),
        };
        Ok(msg)
    }
}

// ======================== mDNS / Service Models ========================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MDNSResult {
    #[serde(rename = "name")]
    pub instance: String,
    #[serde(rename = "type")]
    pub service: String,
    #[serde(rename = "domain")]
    pub domain: String,
    #[serde(rename = "hostname")]
    pub host_name: String,
    #[serde(rename = "port")]
    pub port: u16,
    #[serde(default, rename = "text")]
    pub text: Vec<String>,
    #[serde(default, rename = "ttl")]
    pub ttl: u32,
    #[serde(default, rename = "addripv4")]
    pub addr_ipv4: Vec<String>,
    #[serde(default, rename = "addripv6")]
    pub addr_ipv6: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FindmDNS {
    #[serde(rename = "Service")]
    pub service: String,
    #[serde(rename = "Domain")]
    pub domain: String,
    #[serde(rename = "Second")]
    pub second: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanPort {
    #[serde(rename = "Host")]
    pub host: String,
    #[serde(rename = "StartPort")]
    pub start_port: u16,
    #[serde(rename = "EndPort")]
    pub end_port: u16,
}
