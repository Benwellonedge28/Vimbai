# POST: post_product_cost_calculation

**Family:** costing. **Status:** Proposed / NotRun.  
**Pinned handler:** [post_product_cost_calculation](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L387). Git blob `f52bb25cf1e97594c0075e41950c32098ef6230b`. Observed handler extractors/context: Json. 

## Registered routes

- `POST /absorption-costing/product-costs/calculate` in service root; [registration line 17973](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L17973).
- `POST /product-costs/calculate` in service root; [registration line 17982](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L17982).

## Preservation and authority

Costing owns qualified derived cost and method evidence. Use exact Common values and canonical Calculations where appropriate; Inventory retains physical stock and Accounting/Ledger owns recognition. Compare named immutable product cost revisions and source lineage before preserving successful qualification.

## Acceptance

If this POST is a read, preview or calculation, independently prove no business mutation. Otherwise bind the intent and verify owner disposition separately from the transport response; unknown outcomes resolve at the original identity. Compare the declared routes in their separately assembled mount profiles; same handler is not evidence of identical deployed behavior or inherited access. Use only synthetic scopes and approved captures; record build/profile, exact typed request and response classifications, and independent owner state when relevant. An HTTP-shaped success neither proves external delivery nor a durable financial result. Keep supported differences explicit and version changes instead of silently deleting legacy routes. Related [test source](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/costing_prefixes_http.rs) is context only, not evidence this route ran or passed.
