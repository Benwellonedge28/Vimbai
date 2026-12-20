<!-- Correlate read-only contractor cost line independently; planned design only, no implementation claimed. -->

# Ownership

This file owns Correlate read-only contractor cost line independently.

# Does not own

This file does not own Physical work or operation, equipment actuation, authorization issuance, payment execution, or Ledger posting.

# Invariants

Invoice does not establish applied aggregate or paid status

# Integration

~~~text
Costing line proof and contractor invoice ref
   ↓
Correlate read-only contractor cost line independently
   ↓
Maintenance dashboard
~~~

# Scalability

Index or page scoped contractor cost evidence data at pinned source cuts with bounded working memory

# Determinism

Verify editions before contractor cost evidence qualification and preserve original identity on identical replay

# Resource safety

Check scope before loading contractor cost evidence metadata, enforce configured budgets and require Safe Rust

# Errors

Missing, stale or incompatible contractor cost evidence proof remains unresolved, not an operational outcome

# Serialization

Typed original scope, evidence revision, effective/observed cut and explicit contractor cost evidence evidence state

# Testing

**Proposed; NotRun.** USD60 approved line plus unknown job summary
