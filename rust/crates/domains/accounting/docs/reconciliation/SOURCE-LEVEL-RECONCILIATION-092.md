# Source reconciliation 092
Baseline: 2d52888d0b9532e0b9586e251aad44dc9bfca575. Read-only.
- find.rs blob de1be055ecc52582b15f1f61e20f5b059b2568fe, 10001–10165, EOF: preserve draft status and not-posted label, subject to authorization.
- measures.rs blob dc3b7145293f51943be5b280100db4183e46ec63, 10001–15000, next 15001: explicit account numbers may repeat; period aggregation loops over them. As-of balances use separate reads. Document and tax parse failures become zero. Entry counts exclude other statuses. Require canonical scope, unique selection, typed outcomes, snapshot and complete lifecycle evidence. Delegate arithmetic to declared Common capabilities; no upstream implementation inspected.
- progress.rs blob 2897593088cd6ecdf41b3c31551d45945e927a63, 10001–15000, next 15001: parse failures become zero for obligations and tax, missing count becomes zero, zero revenue yields zero margin, no drafts implies all posted. Require explicit unknown/undefined/partial states and authoritative completeness. Preserve continuous reporting and draft visibility. No consumer-specific dispatch.
No Rust changes or tests executed. Adapter guarantees remain unverified.
