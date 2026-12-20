<!-- Represent elapsed, waiting and hands-on durations distinctly; planned design only, no implementation claimed. -->

# Ownership

This file owns Represent elapsed, waiting and hands-on durations distinctly.

# Does not own

This file does not own Physical work or operation, equipment actuation, authorization issuance, payment execution, or Ledger posting.

# Invariants

A reversed interval rejects; elapsed restoration may remain open

# Integration

~~~text
Qualified timeline events and exact durations
   ↓
Represent elapsed, waiting and hands-on durations distinctly
   ↓
History reporting
~~~

# Scalability

Index or page scoped durations data at pinned source cuts with bounded working memory

# Determinism

Verify editions before durations qualification and preserve original identity on identical replay

# Resource safety

Check scope before loading durations metadata, enforce configured budgets and require Safe Rust

# Errors

Missing, stale or incompatible durations proof remains unresolved, not an operational outcome

# Serialization

Typed original scope, evidence revision, effective/observed cut and explicit durations evidence state

# Testing

**Proposed; NotRun.** 20 diagnostic 40 hands-on and30 wait with no release
