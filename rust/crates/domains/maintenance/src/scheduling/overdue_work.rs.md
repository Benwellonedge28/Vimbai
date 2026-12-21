<!-- Read qualified due and unresolved status at cutoff; planned design only, no implementation claimed. -->

# Ownership

This file owns Read qualified due and unresolved status at cutoff.

# Does not own

This file does not own Physical work or operation, equipment actuation, authorization issuance, payment execution, or Ledger posting.

# Invariants

Logged unaccepted work cannot reset overdue status

# Integration

~~~text
Recurrence refs and qualified accepted service anchor
   ↓
Read qualified due and unresolved status at cutoff
   ↓
Backlog viewer
~~~

# Scalability

Index or page scoped overdue work data at pinned source cuts with bounded working memory

# Determinism

Verify editions before overdue work qualification and preserve original identity on identical replay

# Resource safety

Check scope before loading overdue work metadata, enforce configured budgets and require Safe Rust

# Errors

Missing, stale or incompatible overdue work proof remains unresolved, not an operational outcome

# Serialization

Typed original scope, evidence revision, effective/observed cut and explicit overdue work evidence state

# Testing

**Proposed; NotRun.** Draft service leaves one existing due recurrence open
