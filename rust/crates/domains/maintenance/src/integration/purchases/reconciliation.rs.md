<!-- Compare exact purchase owner receipts against original scope and op; planned design only, no implementation claimed. -->

# Ownership

This file owns Compare exact purchase owner receipts against original scope and op.

# Does not own

This file does not own Physical work or operation, equipment actuation, authorization issuance, payment execution, or Ledger posting.

# Invariants

Equal payload values might be different Books

# Integration

~~~text
Purchases outcome and original request id
   ↓
Compare exact purchase owner receipts against original scope and op
   ↓
Admin integration review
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

**Proposed; NotRun.** Cross-Book receipt rejects despite same amount
