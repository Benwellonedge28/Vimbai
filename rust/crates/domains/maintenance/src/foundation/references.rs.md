<!-- Carry independently sourced object and facility refs; planned design only, no implementation claimed. -->

# Ownership

This file owns Carry independently sourced object and facility refs.

# Does not own

This file does not own Physical work or operation, equipment actuation, authorization issuance, payment execution, or Ledger posting.

# Invariants

References preserve older evidence when physical location later changes

# Integration

~~~text
Qualified Facilities and object refs
   ↓
Carry independently sourced object and facility refs
   ↓
Case reader
~~~

# Scalability

Index or page scoped references data at pinned source cuts with bounded working memory

# Determinism

Verify editions before references qualification and preserve original identity on identical replay

# Resource safety

Check scope before loading references metadata, enforce configured budgets and require Safe Rust

# Errors

Missing, stale or incompatible references proof remains unresolved, not an operational outcome

# Serialization

Typed original scope, evidence revision, effective/observed cut and explicit references evidence state

# Testing

**Proposed; NotRun.** Same-name moved position retains historical attachment
