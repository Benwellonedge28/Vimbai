<!-- Carry exact approved plan edition reference; planned design only, no implementation claimed. -->

# Ownership

This file owns Carry exact approved plan edition reference.

# Does not own

This file does not own Physical work or operation, equipment actuation, authorization issuance, payment execution, or Ledger posting.

# Invariants

Approved plan cannot authorize superseded work edition by itself

# Integration

~~~text
Planning owner and task scope
   ↓
Carry exact approved plan edition reference
   ↓
Work record read model
~~~

# Scalability

Index or page scoped maintenance plan reference data at pinned source cuts with bounded working memory

# Determinism

Verify editions before maintenance plan reference qualification and preserve original identity on identical replay

# Resource safety

Check scope before loading maintenance plan reference metadata, enforce configured budgets and require Safe Rust

# Errors

Missing, stale or incompatible maintenance plan reference proof remains unresolved, not an operational outcome

# Serialization

Typed original scope, evidence revision, effective/observed cut and explicit maintenance plan reference evidence state

# Testing

**Proposed; NotRun.** Old plan still auditable without auto-upgrade
