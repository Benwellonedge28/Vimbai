# POST: post_invoice_discount_quote

**Family:** invoicing. **Status:** Proposed / NotRun.  
**Pinned handler:** [post_invoice_discount_quote](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L13908). Git blob `f52bb25cf1e97594c0075e41950c32098ef6230b`. Observed handler extractors/context: RawQuery, HeaderMap, Json, GraphState. Source call references: invoicing::discounts::quote_discounts. 

## Registered routes

- `POST /invoices/discounts/quote` in service root; [registration line 18357](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L18357).

## Preservation and authority

Invoicing owns scoped invoice intent and lifecycle. Documents supplies exact artifact proof; Financial authority and externally observed settlement stay separate. Pin rule edition and explicit order/rounding; an inert quote must not consume eligibility or modify invoice/ledger state.

## Acceptance

If this POST is a read, preview or calculation, independently prove no business mutation. Otherwise bind the intent and verify owner disposition separately from the transport response; unknown outcomes resolve at the original identity. Do not infer additional aliases or other supported methods. Use only synthetic scopes and approved captures; record build/profile, exact typed request and response classifications, and independent owner state when relevant. An HTTP-shaped success neither proves external delivery nor a durable financial result. Keep supported differences explicit and version changes instead of silently deleting legacy routes. Related [test source](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/invoicing_http.rs) is context only, not evidence this route ran or passed.
