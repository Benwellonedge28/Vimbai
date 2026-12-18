# DELETE /accounting/measures/:name

**Status:** Proposed parity gate / NotRun.

**Pinned registration:** DELETE `/accounting/measures/:name` and `/records/accounting/measures/:name`; path fields: `name`. [registration](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/accounting_book.rs#L2388) at Git blob `09bc62ee8fff69ce25750a80a6c88f6a8604e97a`. Handler [delete_measure](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/accounting_book.rs#L1022). Observed extractor/context types: Path, HeaderMap, GraphState.

**Composition:** [records router merge](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L9069), then [graph-gated API composition](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/lib.rs#L1086) when a graph exists. This work does not verify a deployed gateway, identity decision or effective middleware on any runtime. [Related test source](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/accounting_end_to_end_http.rs) is context, not execution or a claim it covers this exact registration.

## Authority and results

Definitions organise scoped semantics, not posting rights. Preserve versioned meaning and historical references during defaults, creation and retirement.

## Acceptance

Prove the exact removal/retirement policy against admitted scope, retaining protected historical records and original financial effects. A missing/inaccessible record must never be replaced by a wider lookup. Check both alias forms with the same synthetic authorized fixture, request and governing policy. Preserve method, exact scoped meaning, error classes and pagination; a separate schema or route gap needs a versioned decision.

Use isolated synthetic data and compare assembled runtime route and direct-handler evidence separately. Record exact profile, route, method, scope, payload/result schema, currency and independently verified state/receipt when relevant. Use Safe Rust only.
