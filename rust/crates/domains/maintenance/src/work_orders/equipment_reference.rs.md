<!-- Correlate work order to exact object/asset refs; planned design only, no implementation claimed. -->

# Ownership

This file owns Correlate work order to exact object/asset refs.

# Does not own

This file does not own Physical work or operation, equipment actuation, authorization issuance, payment execution, or Ledger posting.

# Invariants

Same number from different object cannot replay

# Integration

~~~text
Qualified Assets/object source proof
   ↓
Correlate work order to exact object/asset refs
   ↓
Work reconciliation
~~~

# Scalability

Index or page scoped equipment reference data at pinned source cuts with bounded working memory

# Determinism

Verify editions before equipment reference qualification and preserve original identity on identical replay

# Resource safety

Check scope before loading equipment reference metadata, enforce configured budgets and require Safe Rust

# Errors

Missing, stale or incompatible equipment reference proof remains unresolved, not an operational outcome

# Serialization

Typed original scope, evidence revision, effective/observed cut and explicit equipment reference evidence state

# Testing

**Proposed; NotRun.** Wrong asset mapping with same number refuses after crash
