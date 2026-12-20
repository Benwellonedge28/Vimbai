<!-- Track administrative priority and consequence evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns Track administrative priority and consequence evidence.

# Does not own

This file does not own Physical work or operation, equipment actuation, authorization issuance, payment execution, or Ledger posting.

# Invariants

Score cannot override missing proof

# Integration

~~~text
Candidate criteria by scoped edition
   ↓
Track administrative priority and consequence evidence
   ↓
Work-order reviews
~~~

# Scalability

Index or page scoped priority data at pinned source cuts with bounded working memory

# Determinism

Verify editions before priority qualification and preserve original identity on identical replay

# Resource safety

Check scope before loading priority metadata, enforce configured budgets and require Safe Rust

# Errors

Missing, stale or incompatible priority proof remains unresolved, not an operational outcome

# Serialization

Typed original scope, evidence revision, effective/observed cut and explicit priority evidence state

# Testing

**Proposed; NotRun.** Cheap/high priority A missing mandatory evidence remains excluded
