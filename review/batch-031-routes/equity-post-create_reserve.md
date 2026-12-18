# POST: create_reserve

**Family:** equity. **Status:** Proposed / NotRun.  
**Pinned handler:** [create_reserve](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L6468). Git blob `f52bb25cf1e97594c0075e41950c32098ef6230b`. Observed handler extractors/context: RawQuery, HeaderMap, Json, GraphState. 

## Registered routes

- `POST /records/general-reserve/reserves` in records subtree; [registration line 9198](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L9198).
- `POST /general-reserve/reserves` in service root; [registration line 19250](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L19250).
- `POST /general-reserve/reserves/create` in service root; [registration line 19284](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L19284).

## Preservation and authority

Equity owns holder and corporate-action evidence; Accounting interprets and Ledger alone attests commitment. An action record never initiates trades, custody or transfers. Apply exact eligible source amount, purpose and approval against matching balance revision; chart authority and Ledger receipt remain independent.

## Acceptance

If this POST is a read, preview or calculation, independently prove no business mutation. Otherwise bind the intent and verify owner disposition separately from the transport response; unknown outcomes resolve at the original identity. Compare the declared routes in their separately assembled mount profiles; same handler is not evidence of identical deployed behavior or inherited access. Use only synthetic scopes and approved captures; record build/profile, exact typed request and response classifications, and independent owner state when relevant. An HTTP-shaped success neither proves external delivery nor a durable financial result. Keep supported differences explicit and version changes instead of silently deleting legacy routes. Related [test source](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/equity_published_addresses_http.rs) is context only, not evidence this route ran or passed.
