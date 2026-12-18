# GET /accounting-standards/organizations/:organization_id/policies/:policy_area

**Status:** Proposed parity gate / NotRun.

**Pinned registration:** GET `/accounting-standards/organizations/:organization_id/policies/:policy_area` and `/records/accounting-standards/organizations/:organization_id/policies/:policy_area`; path fields: `organization_id`, `policy_area`. [registration](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/accounting_standards.rs#L380) at Git blob `d379d5262f9d856c6fda639988fd1aef531585df`. Handler [policy_for_area](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/accounting_standards.rs#L264). Observed extractor/context types: Path, RawQuery, HeaderMap, GraphState. Observed qualified-source call names: service::policy_for_area.

**Composition:** [records router merge](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L9065), then [graph-gated API composition](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/lib.rs#L1086) when a graph exists. This work does not verify a deployed gateway, identity decision or effective middleware on any runtime. [Related test source](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/prefixed_addresses_http.rs) is context, not execution or a claim it covers this exact registration.

## Authority and results

Accounting standards catalogue and policy remain edition-, jurisdiction- and purpose-dependent. Configuration and compliance results are not statutory approval; bind any effective change to exact authorized scope and immutable evidence.

## Acceptance

Compare stable read semantics for an exact admitted scope and cutoff. Verify supported cursor/filter restrictions, presence and typed shape, and prove no protected mutation by independent owner state. Do not flatten absent/unknown/empty into one result. Check both alias forms with the same synthetic authorized fixture, request and governing policy. Preserve method, exact scoped meaning, error classes and pagination; a separate schema or route gap needs a versioned decision.

Use isolated synthetic data and compare assembled runtime route and direct-handler evidence separately. Record exact profile, route, method, scope, payload/result schema, currency and independently verified state/receipt when relevant. Use Safe Rust only.
