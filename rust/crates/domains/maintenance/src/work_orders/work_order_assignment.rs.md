<!-- Record administrative assignment intent and current authorization; planned design only, no implementation claimed. -->

# Ownership

This file owns Record administrative assignment intent and current authorization.

# Does not own

This file does not own Physical work or operation, equipment actuation, authorization issuance, payment execution, or Ledger posting.

# Invariants

Offline actor data doesn't grant applied assignment

# Integration

~~~text
Qualified current work assignment approval
   ↓
Record administrative assignment intent and current authorization
   ↓
Work review queue
~~~

# Scalability

Index or page scoped work order assignment data at pinned source cuts with bounded working memory

# Determinism

Verify editions before work order assignment qualification and preserve original identity on identical replay

# Resource safety

Check scope before loading work order assignment metadata, enforce configured budgets and require Safe Rust

# Errors

Missing, stale or incompatible work order assignment proof remains unresolved, not an operational outcome

# Serialization

Typed original scope, evidence revision, effective/observed cut and explicit work order assignment evidence state

# Testing

**Proposed; NotRun.** Offline pending without approval stays provisional
