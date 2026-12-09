//! Accepts vanilla client connections like `vanilla_server`, parses every message
//! and forwards it to a real server like `vanilla_client` would, in order to check
//! that messages parse and are valid.
//!
//! The username is used as the password both for the local server and the upstream server.
//!
//! Listens on 3725 (auth) and 8086 (world).
//!
//! Usage: `vanilla_passthrough [UPSTREAM_AUTH_ADDRESS]` (default `127.0.0.1:3724`).

mod auth;
mod world;

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use wow_srp::server::SrpServer;
use wow_srp::SESSION_KEY_LENGTH;

pub const DEFAULT_UPSTREAM: &str = "127.0.0.1:3724";
pub const WORLD_ADDRESS: &str = "127.0.0.1:8086";

pub struct Upstream {
    pub session_key: [u8; SESSION_KEY_LENGTH as usize],
    pub world_address: String,
    pub realm_id: u8,
}

pub struct User {
    pub server: SrpServer,
    pub upstream: Upstream,
}

pub type Users = Arc<Mutex<HashMap<String, User>>>;

#[tokio::main]
async fn main() {
    let upstream_auth = Arc::new(
        std::env::args()
            .nth(1)
            .unwrap_or_else(|| DEFAULT_UPSTREAM.to_string()),
    );
    let users: Users = Arc::new(Mutex::new(HashMap::new()));

    let auth_server = tokio::spawn(auth::auth(users.clone(), upstream_auth));
    let world_server = tokio::spawn(world::world(users));

    let (a, w) = tokio::join!(auth_server, world_server);
    a.unwrap();
    w.unwrap();
}
