<!-- Store separate estimate and observed typed durations; planned design only, no implementation claimed. -->

# Ownership

This file owns Store separate estimate and observed typed durations.

# Does not own

This file does not own Physical work or operation, equipment actuation, authorization issuance, payment execution, or Ledger posting.

# Invariants

Estimate not actuation or confirmed restoration time

# Integration

~~~text
Scoped planning estimate and qualified actuals
   ↓
Store separate estimate and observed typed durations
   ↓
Duration comparison
~~~

# Scalability

Index or page scoped estimated duration data at pinned source cuts with bounded working memory

# Determinism

Verify editions before estimated duration qualification and preserve original identity on identical replay

# Resource safety

Check scope before loading estimated duration metadata, enforce configured budgets and require Safe Rust

# Errors

Missing, stale or incompatible estimated duration proof remains unresolved, not an operational outcome

# Serialization

Typed original scope, evidence revision, effective/observed cut and explicit estimated duration evidence state

# Testing

**Proposed; NotRun.** Estimate coexists with 20 diagnosis and40 repair and no release
