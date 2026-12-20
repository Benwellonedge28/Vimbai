<!-- Compare exact approved and posted proof separately from projected amounts; planned design only, no implementation claimed. -->

# Ownership

This file owns Compare exact approved and posted proof separately from projected amounts.

# Does not own

This file does not own Physical operations, equipment control, legal clearance, posting or financial settlement.

# Invariants

Unknown or mixed-currency figures not combined

# Integration

~~~text
Costing evidence, accounting status and cuts
   ↓
Compare exact approved and posted proof separately from projected amounts
   ↓
Accounting audit
~~~

# Scalability

Index scoped reconciliation references and paginate under one verified cut and bounded working set

# Determinism

Pin owner issuance, exact edition and original operation before comparing reconciliation evidence

# Resource safety

Validate scope and current access before exposing any reconciliation metadata; Safe Rust only

# Errors

Missing, stale or mismatched reconciliation proof is explicit and cannot produce a verified outcome

# Serialization

Typed Book, independent owner and scoped reconciliation reference plus exact evidence cut

# Testing

**Proposed; NotRun.** Approved USD60 and no aggregate don't claim posting
