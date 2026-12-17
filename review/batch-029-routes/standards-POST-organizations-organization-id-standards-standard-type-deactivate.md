# POST /accounting-standards/organizations/:organization_id/standards/:standard_type/deactivate

**Status:** Proposed parity gate / NotRun.

**Pinned registration:** POST `/accounting-standards/organizations/:organization_id/standards/:standard_type/deactivate` and `/records/accounting-standards/organizations/:organization_id/standards/:standard_type/deactivate`; path fields: `organization_id`, `standard_type`. [registration](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/accounting_standards.rs#L370) at Git blob `d379d5262f9d856c6fda639988fd1aef531585df`. Handler [deactivate_standard](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/accounting_standards.rs#L167). Observed extractor/context types: Path, RawQuery, HeaderMap, Json, GraphState. Observed qualified-source call names: service::deactivate_standard.

**Composition:** [records router merge](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L9065), then [graph-gated API composition](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/lib.rs#L1086) when a graph exists. This work does not verify a deployed gateway, identity decision or effective middleware on any runtime. [Related test source](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/prefixed_addresses_http.rs) is context, not execution or a claim it covers this exact registration.

## Authority and results

Accounting standards catalogue and policy remain edition-, jurisdiction- and purpose-dependent. Configuration and compliance results are not statutory approval; bind any effective change to exact authorized scope and immutable evidence.

## Acceptance

Submit one approved scoped synthetic intent and observe authoritative result separately from transport response. Where the route has durable effects, exact retry resolves original identity; changed intent or stale evidence must fail without a partial write. Do not treat proposal, simulation or external notification as effect evidence. Check both alias forms with the same synthetic authorized fixture, request and governing policy. Preserve method, exact scoped meaning, error classes and pagination; a separate schema or route gap needs a versioned decision.

Use isolated synthetic data and compare assembled runtime route and direct-handler evidence separately. Record exact profile, route, method, scope, payload/result schema, currency and independently verified state/receipt when relevant. Use Safe Rust only.
