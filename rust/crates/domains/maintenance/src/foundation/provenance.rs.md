<!-- Bind evidence origin, issuer, calibration and revision; planned design only, no implementation claimed. -->

# Ownership

This file owns Bind evidence origin, issuer, calibration and revision.

# Does not own

This file does not own Physical work or operation, equipment actuation, authorization issuance, payment execution, or Ledger posting.

# Invariants

Equal text and timestamps cannot override different source epoch

# Integration

~~~text
Observation source and qualified corroboration
   ↓
Bind evidence origin, issuer, calibration and revision
   ↓
Audit trace
~~~

# Scalability

Index or page scoped provenance data at pinned source cuts with bounded working memory

# Determinism

Verify editions before provenance qualification and preserve original identity on identical replay

# Resource safety

Check scope before loading provenance metadata, enforce configured budgets and require Safe Rust

# Errors

Missing, stale or incompatible provenance proof remains unresolved, not an operational outcome

# Serialization

Typed original scope, evidence revision, effective/observed cut and explicit provenance evidence state

# Testing

**Proposed; NotRun.** Late corrected observation preserves both revisions
