<!-- Verify assets-integration receipts by exact scoped operation; planned design only, no implementation claimed. -->

# Ownership

This file owns Verify assets-integration receipts by exact scoped operation.

# Does not own

This file does not own Physical work or operation, equipment actuation, authorization issuance, payment execution, or Ledger posting.

# Invariants

Known intake doesn't prove durable owner effect

# Integration

~~~text
Assets result lookup and original intent digest
   ↓
Verify assets-integration receipts by exact scoped operation
   ↓
Maintenance reconciliation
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

**Proposed; NotRun.** Lost owner reply resolves original op once
