<!-- Retain tri-state evidence independently; planned design only, no implementation claimed. -->

# Ownership

This file owns retain tri-state evidence independently for ProbabilityFact and current assessment edition.

# Does not own

This file does not own payment execution, physical control, Accounting recognition or Ledger posting.

# Invariants

Missing or invalid evidence cannot default to qualified true

# Integration

~~~text
Scoped ProbabilityFact and current assessment edition
   ↓
Retain tri-state evidence independently
   ↓
Authorized probability evidence view
~~~

# Scalability

Use bounded pages and a scoped probability evidence index pinned to the requested cutoff.

# Determinism

Freeze exact identities, authority and source editions; preserve original operation semantics.

# Resource safety

Check current reader authorization and each evidence scope before dereferencing.

# Errors

EvidenceMissing or RevisionConflict retains original probability evidence unchanged.

# Serialization

Versioned scope, ProbabilityFact and current assessment edition, provenance and disjoint qualification status.

# Testing

**Proposed; NotRun.** Legacy preview stays readable without treating USD80 recognized.
