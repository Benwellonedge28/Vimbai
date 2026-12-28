#![forbid(unsafe_code)]
//! The sync server: the Book surface a device reaches, and nothing else.
//!
//! The app is offline-first. A device that has been away has a queue of encrypted entries to push and a sequence to pull,
//! and it wants to do that against something small, quick and always there - not against the process that also posts
//! journals. So this binary serves that surface from the same handlers the engine uses: no second implementation of a
//! push, no second idea of who is a member of a Book, just a narrower door.
//!
//!     vimbai-sync --port 8100 --data-dir /var/lib/vimbai
//!
//! Behind no gateway at all, it applies the gateway's own rules (see `vimbai_gateway`), because a device presents a token
//! and the engine expects `X-User-Id` to have been put there by somebody who verified it.

mod surface;

use std::net::SocketAddr;
use std::path::PathBuf;

use axum::body::Body;
use axum::extract::Request;
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use serde_json::json;
use vimbai_gateway::addresses;
use vimbai_gateway::gateway;
use vimbai_gateway::Gateway;

fn main() {
    vimbai_books::configuration::currency_list::start();
    let options = Options::from_args(std::env::args().skip(1));
    let store = options.store_file();
    std::env::set_var("VIMBAI_JWT_SECRET", options.secret());
    std::env::set_var("VIMBAI_STORE_FILE", &store);

    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("cannot start the sync server");
    runtime.block_on(serve(options));
}

async fn serve(options: Options) {
    let address: SocketAddr = options
        .bind
        .parse()
        .unwrap_or_else(|_| panic!("cannot read the address {} as host:port", options.bind));
    let listener = tokio::net::TcpListener::bind(address)
        .await
        .unwrap_or_else(|err| panic!("cannot bind {address}: {err}"));
    // the port it actually landed on, so a caller may say port 0 and read the answer back
    let address = listener.local_addr().unwrap_or(address);

    println!(
        "vimbai-sync listening on {address} (data in {})",
        options.data_dir.display()
    );
    let engine = api::router();
    let gateway = Gateway {
        secret: std::env::var("VIMBAI_JWT_SECRET").unwrap_or_default(),
        mounts: addresses::mounts(addresses::manifest()),
        // the sync server already refuses everything outside its own surface, so no prefix is left out here
        unserved: Vec::new(),
        engine: engine.clone(),
    };
    let served = api::governed(engine.layer(axum::middleware::from_fn(surface_only)).layer(
        axum::middleware::from_fn_with_state(gateway, gateway::check),
    ));
    axum::serve(listener, served)
        .await
        .unwrap_or_else(|err| panic!("the sync server stopped: {err}"));
}

/// Refuse anything outside the sync surface, before the gateway rules run so a client learns why rather than getting a
/// 401 about a door that was never going to open.
async fn surface_only(request: Request<Body>, next: Next) -> Response {
    let path = request.uri().path().to_string();
    if surface::serves(&path) {
        return next.run(request).await;
    }
    (
        axum::http::StatusCode::NOT_FOUND,
        axum::Json(json!({
            "detail": surface::outside(&path),
            "error": surface::outside(&path),
        })),
    )
        .into_response()
}

/// Where this server listens when no argument says otherwise.
///
/// The cluster sets `VIMBAI_SYNC_ADDR` and declares the container port it names, the same way the engine reads
/// `VIMBAI_API_ADDR`. Nothing read it, so the pod listened on `127.0.0.1:8100` while the manifest published 8099: a container
/// that reports no listener on the port it declares, and a sync endpoint no client can reach.
fn default_bind(lookup: impl Fn(&str) -> Option<String>) -> String {
    lookup("VIMBAI_SYNC_ADDR")
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "127.0.0.1:8100".to_string())
}

struct Options {
    bind: String,
    data_dir: PathBuf,
}

impl Options {
    fn from_args(args: impl Iterator<Item = String>) -> Self {
        let mut options = Options {
            bind: default_bind(|name| std::env::var(name).ok()),
            data_dir: std::env::temp_dir().join("vimbai-sync"),
        };
        let mut args = args.peekable();
        while let Some(arg) = args.next() {
            let mut value = || {
                args.next()
                    .unwrap_or_else(|| panic!("{arg} needs a value after it"))
            };
            match arg.as_str() {
                "--port" => options.bind = format!("127.0.0.1:{}", value()),
                "--bind" => options.bind = value(),
                "--data-dir" => options.data_dir = PathBuf::from(value()),
                "--help" | "-h" => {
                    println!("vimbai-sync [--port 8100] [--bind host:port] [--data-dir DIR]");
                    std::process::exit(0);
                }
                other => {
                    eprintln!("unknown argument: {other}");
                    std::process::exit(2);
                }
            }
        }
        options
    }

    /// One file, so a sync server can be backed up by copying a directory - the same shape the on-device runtime keeps.
    fn store_file(&self) -> PathBuf {
        std::fs::create_dir_all(&self.data_dir)
            .unwrap_or_else(|err| panic!("cannot create {}: {err}", self.data_dir.display()));
        self.data_dir.join("store.json")
    }

    /// The secret that signs the tokens this server issues.
    ///
    /// A deployment supplies one, and it has to be the secret the engine signs with: this server accepts the engine's tokens and
    /// the engine accepts its own, so a second secret here means every request between them is refused. The environment wins for
    /// that reason. A machine that has not been told one keeps the behaviour it needs to start at all - a file beside the data it
    /// signs for, created once.
    fn secret(&self) -> String {
        if let Some(configured) = common::secret_from_environment() {
            return configured;
        }
        secret_in(&self.data_dir)
    }
}

/// The secret kept beside the data, made on the first start.
fn secret_in(data_dir: &std::path::Path) -> String {
    let path = data_dir.with_file_name("jwt_secret");
    if let Ok(existing) = std::fs::read_to_string(&path) {
        let trimmed = existing.trim();
        if !trimmed.is_empty() && !made_from_the_clock(trimmed) {
            return trimmed.to_string();
        }
    }
    let secret = common::primitives::identifiers::random_hex(48);
    std::fs::write(&path, &secret)
        .unwrap_or_else(|err| panic!("cannot write {}: {err}", path.display()));
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600));
    }
    secret
}

/// Until 2026-12-27 this server wrote its secret from the clock: the nanoseconds since 1970 in 32 digits, the first half of them
/// zero. Somebody who knew roughly when the server first started could work it out and sign in as anybody, so such a secret is
/// replaced and everybody signs in again.
fn made_from_the_clock(secret: &str) -> bool {
    secret.len() == 32
        && secret.starts_with("0000000000000000")
        && secret.bytes().all(|byte| byte.is_ascii_hexdigit())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn address(value: Option<&str>) -> String {
        default_bind(|name| {
            assert_eq!(name, "VIMBAI_SYNC_ADDR");
            value.map(str::to_string)
        })
    }

    #[test]
    fn a_secret_made_from_the_clock_is_replaced_once_and_then_kept() {
        assert!(made_from_the_clock("000000000000000018446744073709ab"));
        assert!(!made_from_the_clock("a secret the owner chose"));
        assert!(!made_from_the_clock("9f86d081884c7d659a2feaa0c55ad015"));

        let home = std::env::temp_dir().join(format!("vimbai-sync-{}", common::ids::service_id()));
        std::fs::create_dir_all(&home).expect("a folder");
        let file = home.join("jwt_secret");
        std::fs::write(&file, "000000000000000018446744073709ab").expect("the old secret");
        let read = || secret_in(&home.join("data"));
        let made = read();
        assert_eq!(made.len(), 96);
        assert_eq!(read(), made, "the secret changed between two starts");
        std::fs::write(&file, "a secret the owner chose").expect("a secret");
        assert_eq!(read(), "a secret the owner chose");
        std::fs::remove_dir_all(&home).expect("the folder goes");
    }

    #[test]
    fn the_configured_address_is_the_one_used() {
        assert_eq!(address(Some("0.0.0.0:8099")), "0.0.0.0:8099");
        assert_eq!(address(Some(" 0.0.0.0:9000 ")), "0.0.0.0:9000");
    }

    #[test]
    fn an_unconfigured_machine_keeps_the_loopback_default() {
        assert_eq!(address(None), "127.0.0.1:8100");
        // an empty variable is a deployment that meant to say nothing, and "" is not a bind address
        assert_eq!(address(Some("")), "127.0.0.1:8100");
    }
}
