<!-- Retain historical facility context reference; planned design only, no implementation claimed. -->

# Ownership

This file owns Retain historical facility context reference.

# Does not own

This file does not own Physical work or operation, equipment actuation, authorization issuance, payment execution, or Ledger posting.

# Invariants

Same display label in moved position not same assignment

# Integration

~~~text
Facilities scope and confirmed position history
   ↓
Retain historical facility context reference
   ↓
Work assessment view
~~~

# Scalability

Index or page scoped facility data at pinned source cuts with bounded working memory

# Determinism

Verify editions before facility qualification and preserve original identity on identical replay

# Resource safety

Check scope before loading facility metadata, enforce configured budgets and require Safe Rust

# Errors

Missing, stale or incompatible facility proof remains unresolved, not an operational outcome

# Serialization

Typed original scope, evidence revision, effective/observed cut and explicit facility evidence state

# Testing

**Proposed; NotRun.** Facility new position retains old assessment linkage
