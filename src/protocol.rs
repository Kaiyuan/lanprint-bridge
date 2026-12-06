//! Wire types shared with the lanPrint desktop client.
//!
//! The bridge is a standalone service and does not depend on the desktop
//! workspace, so these definitions are kept in sync manually. They must match
//! `crates/core/src/protocol.rs` in the lanPrint desktop repository: the bridge
//! forwards relay frames verbatim and only parses the signalling frames.

use serde::{Deserialize, Serialize};

/// Cloud bridge: host registration request. The bridge authenticates the
/// request with the server access code and returns a stable share code.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CloudRegisterRequest {
    pub device_id: String,
    pub device_name: String,
    pub version: String,
    #[serde(default)]
    pub api_port: u16,
    #[serde(default)]
    pub old_share_code: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CloudRegisterResponse {
    pub share_code: String,
    pub host_token: String,
    pub expires_at: i64,
    pub server_version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CloudConnectRequest {
    pub share_code: String,
    #[serde(default)]
    pub device_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CloudConnectResponse {
    pub session_token: String,
    pub device_id: String,
    pub device_name: String,
    pub server_url: String,
    pub address_hint: String,
    pub port_hint: u16,
    pub expires_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CloudError {
    pub error: String,
    pub message: String,
}

/// Frames multiplexed over the bridge WebSocket. Request/response bodies are
/// chunked and base64 encoded so that a single WebSocket can carry large print
/// jobs and scans without interfering with signalling frames.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "t", rename_all = "snake_case")]
pub enum RelayFrame {
    Hello {
        role: String,
        device_id: String,
        name: String,
    },
    Request {
        id: u64,
        method: String,
        path: String,
        headers: Vec<(String, String)>,
        content_length: u64,
    },
    RequestChunk {
        id: u64,
        data: String,
        last: bool,
    },
    Response {
        id: u64,
        status: u16,
        headers: Vec<(String, String)>,
        content_length: u64,
    },
    ResponseChunk {
        id: u64,
        data: String,
        last: bool,
    },
    Error {
        id: u64,
        status: u16,
        message: String,
    },
    Ping {
        ts: i64,
    },
    Pong {
        ts: i64,
    },
    Bye {
        reason: String,
    },
}
