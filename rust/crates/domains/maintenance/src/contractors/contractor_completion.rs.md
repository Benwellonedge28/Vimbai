<!-- Retain contractor-asserted completion claim per scoped edition; planned design only, no implementation claimed. -->

# Ownership

This file owns Retain contractor-asserted completion claim per scoped edition.

# Does not own

This file does not own Physical work or operation, equipment actuation, authorization issuance, payment execution, or Ledger posting.

# Invariants

Completion claim not buyer acceptance or supplier payable

# Integration

~~~text
Contractor claim evidence and original work scope
   ↓
Retain contractor-asserted completion claim per scoped edition
   ↓
Work status
~~~

# Scalability

Index or page scoped contractor completion data at pinned source cuts with bounded working memory

# Determinism

Verify editions before contractor completion qualification and preserve original identity on identical replay

# Resource safety

Check scope before loading contractor completion metadata, enforce configured budgets and require Safe Rust

# Errors

Missing, stale or incompatible contractor completion proof remains unresolved, not an operational outcome

# Serialization

Typed original scope, evidence revision, effective/observed cut and explicit contractor completion evidence state

# Testing

**Proposed; NotRun.** Completed claim for ten and only seven accepted
