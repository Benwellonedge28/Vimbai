<!-- Relate documented work-task assignment and applicable version; planned design only, no implementation claimed. -->

# Ownership

This file owns Relate documented work-task assignment and applicable version.

# Does not own

This file does not own Physical work or operation, equipment actuation, authorization issuance, payment execution, or Ledger posting.

# Invariants

Task ref and completion proof are independent

# Integration

~~~text
Qualified assignment and applicable procedure-edition refs
   ↓
Relate documented work-task assignment and applicable version
   ↓
Audit review
~~~

# Scalability

Index or page scoped task assignment data at pinned source cuts with bounded working memory

# Determinism

Verify editions before task assignment qualification and preserve original identity on identical replay

# Resource safety

Check scope before loading task assignment metadata, enforce configured budgets and require Safe Rust

# Errors

Missing, stale or incompatible task assignment proof remains unresolved, not an operational outcome

# Serialization

Typed original scope, evidence revision, effective/observed cut and explicit task assignment evidence state

# Testing

**Proposed; NotRun.** Older procedure marked complete doesn't certify current scope
