<!-- Assign and resolve immutable work-order identities; planned design only, no implementation claimed. -->

# Ownership

This file owns Assign and resolve immutable work-order identities.

# Does not own

This file does not own Physical work or operation, equipment actuation, authorization issuance, payment execution, or Ledger posting.

# Invariants

Equal local numbers with mismatched object are not same intent

# Integration

~~~text
Scoped object and source plan refs
   ↓
Assign and resolve immutable work-order identities
   ↓
Work-order repository
~~~

# Scalability

Index or page scoped work order identity data at pinned source cuts with bounded working memory

# Determinism

Verify editions before work order identity qualification and preserve original identity on identical replay

# Resource safety

Check scope before loading work order identity metadata, enforce configured budgets and require Safe Rust

# Errors

Missing, stale or incompatible work order identity proof remains unresolved, not an operational outcome

# Serialization

Typed original scope, evidence revision, effective/observed cut and explicit work order identity evidence state

# Testing

**Proposed; NotRun.** Crash recovery retrieves original correct work record only
