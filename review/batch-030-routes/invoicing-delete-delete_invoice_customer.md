# DELETE: delete_invoice_customer

**Family:** invoicing. **Status:** Proposed / NotRun.  
**Pinned handler:** [delete_invoice_customer](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L13850). Git blob `f52bb25cf1e97594c0075e41950c32098ef6230b`. Observed handler extractors/context: Path, HeaderMap, GraphState. 

## Registered routes

- `DELETE /customers/:id` in service root; [registration line 18345](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L18345).

## Preservation and authority

Invoicing owns scoped invoice intent and lifecycle. Documents supplies exact artifact proof; Financial authority and externally observed settlement stay separate. Use stable authoritative participant and Book scope; retiring a customer link cannot rewrite issued invoices or identity lineage.

## Acceptance

Confirm lifecycle and protected retention first; route response is not proof of physical removal or reversal of any earlier financial effect. Do not infer additional aliases or other supported methods. Use only synthetic scopes and approved captures; record build/profile, exact typed request and response classifications, and independent owner state when relevant. An HTTP-shaped success neither proves external delivery nor a durable financial result. Keep supported differences explicit and version changes instead of silently deleting legacy routes. Related [test source](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/invoicing_http.rs) is context only, not evidence this route ran or passed.
