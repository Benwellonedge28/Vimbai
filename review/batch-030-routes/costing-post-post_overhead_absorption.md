# POST: post_overhead_absorption

**Family:** costing. **Status:** Proposed / NotRun.  
**Pinned handler:** [post_overhead_absorption](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L391). Git blob `f52bb25cf1e97594c0075e41950c32098ef6230b`. Observed handler extractors/context: Json. 

## Registered routes

- `POST /absorption-costing/overhead/absorption` in service root; [registration line 17977](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L17977).
- `POST /overhead/absorption` in service root; [registration line 17983](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L17983).

## Preservation and authority

Costing owns qualified derived cost and method evidence. Use exact Common values and canonical Calculations where appropriate; Inventory retains physical stock and Accounting/Ledger owns recognition. Preserve denominator dimensions, named rate basis and method edition; zero or missing basis must not silently yield a charge.

## Acceptance

If this POST is a read, preview or calculation, independently prove no business mutation. Otherwise bind the intent and verify owner disposition separately from the transport response; unknown outcomes resolve at the original identity. Compare the declared routes in their separately assembled mount profiles; same handler is not evidence of identical deployed behavior or inherited access. Use only synthetic scopes and approved captures; record build/profile, exact typed request and response classifications, and independent owner state when relevant. An HTTP-shaped success neither proves external delivery nor a durable financial result. Keep supported differences explicit and version changes instead of silently deleting legacy routes. Related [test source](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/costing_prefixes_http.rs) is context only, not evidence this route ran or passed.
