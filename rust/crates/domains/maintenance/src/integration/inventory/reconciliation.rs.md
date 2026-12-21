<!-- Reconcile issued, observed used and returned facts at one cut; planned design only, no implementation claimed. -->

# Ownership

This file owns Reconcile issued, observed used and returned facts at one cut.

# Does not own

This file does not own Physical operations, equipment control, legal clearance, posting or financial settlement.

# Invariants

Residual isn't automatically written off

# Integration

~~~text
Independent Inventory and work facts
   ↓
Reconcile issued, observed used and returned facts at one cut
   ↓
Material summary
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

**Proposed; NotRun.** 7−5−1 leaves1 without stock or Ledger action
