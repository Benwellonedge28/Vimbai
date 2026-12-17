# GET /bank-feed/sync/history

**Status:** Proposed parity gate / NotRun.

**Pinned registration:** GET `/bank-feed/sync/history`; path fields: none in route template. [registration](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/service_bank_feed.rs#L323) at Git blob `f903db83cedfef6378d9ee36992a6de4fb19c088`. Handler [sync_history](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/service_bank_feed.rs#L244). Observed extractor/context types: RawQuery, HeaderMap, GraphState. Observed qualified-source call names: service::sync_history.

**Composition:** [records router merge](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L9067), then [graph-gated API composition](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/lib.rs#L1086) when a graph exists. This work does not verify a deployed gateway, identity decision or effective middleware on any runtime. [Related test source](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/published_addresses_http.rs) is context, not execution or a claim it covers this exact registration.

## Authority and results

Distinguish admitted run intent, observed external read and imported/applied owner evidence; unavailable provider does not produce complete empty results.

## Acceptance

Compare stable read semantics for an exact admitted scope and cutoff. Verify supported cursor/filter restrictions, presence and typed shape, and prove no protected mutation by independent owner state. Do not flatten absent/unknown/empty into one result. Do not assume any unverified alias, gateway rewrite or alternate method.

Use isolated synthetic data and compare assembled runtime route and direct-handler evidence separately. Record exact profile, route, method, scope, payload/result schema, currency and independently verified state/receipt when relevant. Use Safe Rust only.
