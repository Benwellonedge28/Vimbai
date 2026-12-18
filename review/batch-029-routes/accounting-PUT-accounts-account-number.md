# PUT /accounting/accounts/:account_number

**Status:** Proposed parity gate / NotRun.

**Pinned registration:** PUT `/accounting/accounts/:account_number` and `/records/accounting/accounts/:account_number`; path fields: `account_number`. [registration](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/accounting_book.rs#L2290) at Git blob `09bc62ee8fff69ce25750a80a6c88f6a8604e97a`. Handler [update_account](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/accounting_book.rs#L109). Observed extractor/context types: Path, HeaderMap, Json, GraphState. Observed qualified-source call names: book::update_account.

**Composition:** [records router merge](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L9069), then [graph-gated API composition](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/lib.rs#L1086) when a graph exists. This work does not verify a deployed gateway, identity decision or effective middleware on any runtime. [Related test source](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/accounting_end_to_end_http.rs) is context, not execution or a claim it covers this exact registration.

## Authority and results

Accounting owns account purpose and chart policy; the qualified store owns scoped persistence. Preserve stable account number and version; never rename old financial evidence in place.

## Acceptance

Bind updates to intended record revision and scope, disclose incompatible changes via versioned behavior, and retain the old state on conflict or qualified refusal. Check both alias forms with the same synthetic authorized fixture, request and governing policy. Preserve method, exact scoped meaning, error classes and pagination; a separate schema or route gap needs a versioned decision.

Use isolated synthetic data and compare assembled runtime route and direct-handler evidence separately. Record exact profile, route, method, scope, payload/result schema, currency and independently verified state/receipt when relevant. Use Safe Rust only.
