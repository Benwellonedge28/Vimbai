# POST: post_upgrade

**Family:** billing. **Status:** Proposed / NotRun.  
**Pinned handler:** [post_upgrade](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L11109). Git blob `f52bb25cf1e97594c0075e41950c32098ef6230b`. Observed handler extractors/context: RawQuery, Json. Source call references: invoicing::billing::preview_upgrade. 

## Registered routes

- `POST /upgrade` in service root; [registration line 18049](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L18049).

## Preservation and authority

Treat plans, subscriptions and upgrade estimates as scoped metadata and inert estimates where applicable. No money is collected, transferred or guaranteed by these contracts. Compare under the exact approved plan versions and named effective date; quote doesn't mutate plan, charge or grant entitlement.

## Acceptance

If this POST is a read, preview or calculation, independently prove no business mutation. Otherwise bind the intent and verify owner disposition separately from the transport response; unknown outcomes resolve at the original identity. Do not infer additional aliases or other supported methods. Use only synthetic scopes and approved captures; record build/profile, exact typed request and response classifications, and independent owner state when relevant. An HTTP-shaped success neither proves external delivery nor a durable financial result. Keep supported differences explicit and version changes instead of silently deleting legacy routes. Related [test source](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/billing_http.rs) is context only, not evidence this route ran or passed.
