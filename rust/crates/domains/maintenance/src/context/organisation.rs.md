<!-- Scope organizational data attached to work record; planned design only, no implementation claimed. -->

# Ownership

This file owns Scope organizational data attached to work record.

# Does not own

This file does not own Physical work or operation, equipment actuation, authorization issuance, payment execution, or Ledger posting.

# Invariants

Organization label never makes different asset equivalent

# Integration

~~~text
Qualified organization anchor and Book binding
   ↓
Scope organizational data attached to work record
   ↓
Maintenance evidence reader
~~~

# Scalability

Index or page scoped organisation data at pinned source cuts with bounded working memory

# Determinism

Verify editions before organisation qualification and preserve original identity on identical replay

# Resource safety

Check scope before loading organisation metadata, enforce configured budgets and require Safe Rust

# Errors

Missing, stale or incompatible organisation proof remains unresolved, not an operational outcome

# Serialization

Typed original scope, evidence revision, effective/observed cut and explicit organisation evidence state

# Testing

**Proposed; NotRun.** Two organizations use same equipment label without sharing data
