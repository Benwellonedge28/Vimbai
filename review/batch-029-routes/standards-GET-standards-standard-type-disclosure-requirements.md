# GET /accounting-standards/standards/:standard_type/disclosure-requirements

**Status:** Proposed parity gate / NotRun.

**Pinned registration:** GET `/accounting-standards/standards/:standard_type/disclosure-requirements` and `/records/accounting-standards/standards/:standard_type/disclosure-requirements`; path fields: `standard_type`. [registration](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/accounting_standards.rs#L346) at Git blob `d379d5262f9d856c6fda639988fd1aef531585df`. Handler [disclosure_requirements](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/accounting_standards.rs#L69). Observed extractor/context types: Path, HeaderMap. Observed qualified-source call names: service::disclosure_requirements.

**Composition:** [records router merge](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L9065), then [graph-gated API composition](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/lib.rs#L1086) when a graph exists. This work does not verify a deployed gateway, identity decision or effective middleware on any runtime. [Related test source](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/prefixed_addresses_http.rs) is context, not execution or a claim it covers this exact registration.

## Authority and results

Accounting standards catalogue and policy remain edition-, jurisdiction- and purpose-dependent. Configuration and compliance results are not statutory approval; bind any effective change to exact authorized scope and immutable evidence.

## Acceptance

Compare stable read semantics for an exact admitted scope and cutoff. Verify supported cursor/filter restrictions, presence and typed shape, and prove no protected mutation by independent owner state. Do not flatten absent/unknown/empty into one result. Check both alias forms with the same synthetic authorized fixture, request and governing policy. Preserve method, exact scoped meaning, error classes and pagination; a separate schema or route gap needs a versioned decision.

Use isolated synthetic data and compare assembled runtime route and direct-handler evidence separately. Record exact profile, route, method, scope, payload/result schema, currency and independently verified state/receipt when relevant. Use Safe Rust only.
