# POST /bank-feed/connections

**Status:** Proposed parity gate / NotRun.

**Pinned registration:** POST `/bank-feed/connections`; path fields: none in route template. [registration](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/service_bank_feed.rs#L297) at Git blob `f903db83cedfef6378d9ee36992a6de4fb19c088`. Handler [post_connection](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/service_bank_feed.rs#L82). Observed extractor/context types: RawQuery, HeaderMap, Json, GraphState. Observed qualified-source call names: service::create_connection.

**Composition:** [records router merge](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L9067), then [graph-gated API composition](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/lib.rs#L1086) when a graph exists. This work does not verify a deployed gateway, identity decision or effective middleware on any runtime. [Related test source](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/published_addresses_http.rs) is context, not execution or a claim it covers this exact registration.

## Authority and results

Connection identity is provider/account-scoped and non-custodial. Connector registration or balance metadata doesn't establish consent, execution or financial settlement.

## Acceptance

Submit one approved scoped synthetic intent and observe authoritative result separately from transport response. Where the route has durable effects, exact retry resolves original identity; changed intent or stale evidence must fail without a partial write. Do not treat proposal, simulation or external notification as effect evidence. Do not assume any unverified alias, gateway rewrite or alternate method.

Use isolated synthetic data and compare assembled runtime route and direct-handler evidence separately. Record exact profile, route, method, scope, payload/result schema, currency and independently verified state/receipt when relevant. Use Safe Rust only.
