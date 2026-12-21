<!-- Preserve exact typed observed, estimated and qualified units; planned design only, no implementation claimed. -->

# Ownership

This file owns Preserve exact typed observed, estimated and qualified units.

# Does not own

This file does not own Physical work or operation, equipment actuation, authorization issuance, payment execution, or Ledger posting.

# Invariants

No unlabeled conversion or blending across confidence

# Integration

~~~text
Measured observations and Common units
   ↓
Preserve exact typed observed, estimated and qualified units
   ↓
Usage records
~~~

# Scalability

Index or page scoped quantities data at pinned source cuts with bounded working memory

# Determinism

Verify editions before quantities qualification and preserve original identity on identical replay

# Resource safety

Check scope before loading quantities metadata, enforce configured budgets and require Safe Rust

# Errors

Missing, stale or incompatible quantities proof remains unresolved, not an operational outcome

# Serialization

Typed original scope, evidence revision, effective/observed cut and explicit quantities evidence state

# Testing

**Proposed; NotRun.** 5 L observed and another estimate remain separate
