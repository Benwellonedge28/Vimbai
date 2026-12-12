#![forbid(unsafe_code)]
//! How much work the engine takes on at once, and how long it will wait.
//!
//! A store has a small pool of connections and every request that needs one holds it for a moment. Without a ceiling a
//! burst simply queues on that pool: memory grows with the queue, nothing fails visibly, and latency climbs until clients
//! give up on their own. Backpressure belongs at the door, where it can be counted and named, not in the pool where it
//! shows up as a mystery.
//!
//! So the engine admits a bounded number of requests at a time and gives every one of them a deadline. A request that
//! cannot start within its deadline is refused rather than left waiting, and a request that starts but runs past it is
//! cut off, so a slow store costs one caller a clear answer instead of costing everyone their connections.
//!
//! The runtime sets active capacity, queue capacity, and one deadline for a request.
//! An optional rate budget limits request starts across this API process.

use std::num::NonZeroUsize;
use std::sync::Arc;
use std::time::Duration;

use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use axum::{Json, Router};
use security_services::resource_security::{
    fairness::AdmissionGate, policy::AdmissionPolicy, rate_requirements::StartRate,
};
use serde_json::json;
use tokio::{sync::Semaphore, time::Instant};

/// How many requests may run at once, and how long each may take.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    pub in_flight: usize,
    pub timeout: Duration,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            in_flight: 256,
            timeout: Duration::from_secs(30),
        }
    }
}

impl Limits {
    /// The limits a deployment asked for, or the defaults when it asked for nothing.
    ///
    /// A nonsense setting falls back rather than refusing to boot: an engine that will not start because a variable has a
    /// typo in it is worse than an engine running on its defaults.
    pub fn from_env() -> Self {
        let mut limits = Self::default();
        if let Some(count) = read("VIMBAI_API_MAX_IN_FLIGHT").filter(|count| *count > 0) {
            limits.in_flight = count;
        }
        if let Some(millis) = read("VIMBAI_API_TIMEOUT_MS").filter(|millis| *millis > 0) {
            limits.timeout = Duration::from_millis(millis as u64);
        }
        limits
    }
}

fn read(name: &str) -> Option<usize> {
    std::env::var(name).ok()?.trim().parse().ok()
}

#[derive(Clone)]
struct Governed {
    permits: Arc<Semaphore>,
    queue: Arc<AdmissionGate>,
    timeout: Duration,
    rate: Option<Arc<StartRate>>,
}

/// Put the door in front of a router using the default queue capacity.
pub fn govern(router: Router, limits: Limits) -> Router {
    govern_with_limits(router, limits, Limits::default().in_flight, None)
}

pub(crate) fn govern_deployed(router: Router, limits: Limits) -> Router {
    let waiting = read("VIMBAI_API_MAX_WAITING").unwrap_or(Limits::default().in_flight);
    let rate = read("VIMBAI_API_STARTS_PER_SECOND").and_then(NonZeroUsize::new);
    govern_with_limits(router, limits, waiting, rate)
}

fn govern_with_limits(
    router: Router,
    limits: Limits,
    waiting: usize,
    rate: Option<NonZeroUsize>,
) -> Router {
    // Match the executor's physical semaphore limit.
    let active = NonZeroUsize::new(limits.in_flight.clamp(1, Semaphore::MAX_PERMITS))
        .unwrap_or(NonZeroUsize::MIN);
    let waiting = waiting.min(usize::MAX - active.get());
    let duration = limits.timeout.max(Duration::from_nanos(1));
    let policy =
        AdmissionPolicy::new(active, waiting, duration).expect("normalized admission limits");
    let state = Governed {
        permits: Arc::new(Semaphore::new(policy.active().get())),
        queue: AdmissionGate::new(policy),
        timeout: policy.deadline(),
        rate: rate.map(|rate| Arc::new(StartRate::new(rate, active, Instant::now().into_std()))),
    };
    router.layer(axum::middleware::from_fn_with_state(state, admit))
}

fn full(code: &str, waited: &str) -> Response {
    (
        StatusCode::SERVICE_UNAVAILABLE,
        Json(json!({ "code": code, "error": format!("the engine is at its limit: {waited}") })),
    )
        .into_response()
}

fn too_slow(limit: Duration) -> Response {
    (
        StatusCode::GATEWAY_TIMEOUT,
        Json(json!({ "code": "capacity_execution_timeout", "error": format!("the request did not finish within {}ms", limit.as_millis()) })),
    )
        .into_response()
}

async fn admit(State(state): State<Governed>, request: Request, next: Next) -> Response {
    let Some(deadline) = Instant::now().checked_add(state.timeout) else {
        return full(
            "capacity_deadline_invalid",
            "the request deadline is unavailable",
        );
    };
    let Some(_reservation) = state.queue.reserve() else {
        return full("capacity_queue_full", "the waiting queue is full");
    };
    // The executor queues admitted waiters in order. Both stages spend the same deadline.
    let _permit = match tokio::time::timeout_at(deadline, state.permits.acquire()).await {
        Ok(Ok(permit)) => permit,
        Ok(Err(_)) => return full("capacity_closed", "the door is closed"),
        Err(_) => {
            return full(
                "capacity_wait_timeout",
                "no slot came free within the deadline",
            )
        }
    };
    let now = Instant::now();
    if now >= deadline {
        return full(
            "capacity_wait_timeout",
            "no slot came free within the deadline",
        );
    }
    if state
        .rate
        .as_ref()
        .is_some_and(|rate| !rate.try_start(now.into_std()))
    {
        return (
            StatusCode::TOO_MANY_REQUESTS,
            Json(json!({ "code": "capacity_start_rate", "error": "the request start rate is exhausted" })),
        ).into_response();
    }
    match tokio::time::timeout_at(deadline, next.run(request)).await {
        Ok(response) => response,
        Err(_) => too_slow(state.timeout),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_limits_are_settings_with_defaults_that_do_not_refuse_to_boot() {
        assert_eq!(Limits::default().in_flight, 256);
        assert_eq!(Limits::default().timeout, Duration::from_secs(30));
        // a setting that does not parse falls back rather than stopping the engine from starting
        assert!(read("VIMBAI_API_MAX_IN_FLIGHT_THAT_IS_NOT_SET").is_none());
    }

    #[tokio::test]
    async fn a_full_door_rejects_promptly_and_restores_capacity_after_completion() {
        use std::future::Future;

        use axum::{body::Body, routing::get};
        use tokio::sync::Notify;
        use tower::ServiceExt;

        fn request() -> Request {
            axum::http::Request::builder()
                .uri("/")
                .body(Body::empty())
                .unwrap()
        }
        async fn bounded<T>(future: impl Future<Output = T>) -> T {
            tokio::time::timeout(Duration::from_secs(2), future)
                .await
                .unwrap()
        }

        let started = Arc::new(Notify::new());
        let finish = Arc::new(Notify::new());
        let route = {
            let (started, finish) = (started.clone(), finish.clone());
            get(move || {
                let (started, finish) = (started.clone(), finish.clone());
                async move {
                    started.notify_one();
                    finish.notified().await;
                    StatusCode::OK
                }
            })
        };
        let router = govern_with_limits(
            Router::new().route("/", route),
            Limits {
                in_flight: 1,
                timeout: Duration::from_secs(10),
            },
            0,
            None,
        );
        let running = tokio::spawn(router.clone().oneshot(request()));
        bounded(started.notified()).await;

        let refused = bounded(router.clone().oneshot(request())).await.unwrap();
        assert_eq!(refused.status(), StatusCode::SERVICE_UNAVAILABLE);
        let bytes = axum::body::to_bytes(refused.into_body(), 4096)
            .await
            .unwrap();
        let body: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(body["code"], "capacity_queue_full");

        finish.notify_one();
        assert_eq!(
            bounded(running).await.unwrap().unwrap().status(),
            StatusCode::OK
        );
        let running = tokio::spawn(router.oneshot(request()));
        bounded(started.notified()).await;
        finish.notify_one();
        assert_eq!(
            bounded(running).await.unwrap().unwrap().status(),
            StatusCode::OK
        );
    }
}
