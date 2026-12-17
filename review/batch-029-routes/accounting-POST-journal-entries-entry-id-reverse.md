# POST /accounting/journal-entries/:entry_id/reverse

**Status:** Proposed parity gate / NotRun.

**Pinned registration:** POST `/accounting/journal-entries/:entry_id/reverse` and `/records/accounting/journal-entries/:entry_id/reverse`; path fields: `entry_id`. [registration](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/accounting_book.rs#L2337) at Git blob `09bc62ee8fff69ce25750a80a6c88f6a8604e97a`. Handler [reverse_entry](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/accounting_book.rs#L463). Observed extractor/context types: Path, HeaderMap, Json, GraphState. Observed qualified-source call names: book::commit_protected_reversal, book::prepare_protected_reversal, book::reverse_entry.

**Composition:** [records router merge](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L9069), then [graph-gated API composition](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/lib.rs#L1086) when a graph exists. This work does not verify a deployed gateway, identity decision or effective middleware on any runtime. [Related test source](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/accounting_end_to_end_http.rs) is context, not execution or a claim it covers this exact registration.

## Authority and results

Accounting prepares and interprets; Ledger Core validates exact rules and the qualified writer attests state. Distinguish draft/update from linked reversal and durable posting; do not edit committed history.

## Acceptance

Submit one approved scoped synthetic intent and observe authoritative result separately from transport response. Where the route has durable effects, exact retry resolves original identity; changed intent or stale evidence must fail without a partial write. Do not treat proposal, simulation or external notification as effect evidence. Check both alias forms with the same synthetic authorized fixture, request and governing policy. Preserve method, exact scoped meaning, error classes and pagination; a separate schema or route gap needs a versioned decision.

Use isolated synthetic data and compare assembled runtime route and direct-handler evidence separately. Record exact profile, route, method, scope, payload/result schema, currency and independently verified state/receipt when relevant. Use Safe Rust only.
