<!-- Reconcile projected and evidenced amounts by scope and currency; planned design only, no implementation claimed. -->

# Ownership

This file owns Reconcile projected and evidenced amounts by scope and currency.

# Does not own

This file does not own Physical work or operation, equipment actuation, authorization issuance, payment execution, or Ledger posting.

# Invariants

Mixed currencies or incomplete owner coverage cannot certify total

# Integration

~~~text
Estimate and independent exact Costing owner facts
   ↓
Reconcile projected and evidenced amounts by scope and currency
   ↓
Maintenance audit
~~~

# Scalability

Index or page scoped reconciliation data at pinned source cuts with bounded working memory

# Determinism

Verify editions before reconciliation qualification and preserve original identity on identical replay

# Resource safety

Check scope before loading reconciliation metadata, enforce configured budgets and require Safe Rust

# Errors

Missing, stale or incompatible reconciliation proof remains unresolved, not an operational outcome

# Serialization

Typed original scope, evidence revision, effective/observed cut and explicit reconciliation evidence state

# Testing

**Proposed; NotRun.** Actual60 and budget100 with incomplete actuals no definitive available40
