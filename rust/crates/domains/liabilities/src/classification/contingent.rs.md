<!-- Separate contingent estimate from recognized liability; planned design only, no implementation claimed. -->

# Ownership

This file owns separate contingent estimate from recognized liability for ProbabilityEvidence and explicit owner determination.

# Does not own

This file does not own cash execution, physical control, Accounting recognition or Ledger posting.

# Invariants

Missing legacy probability cannot imply recognized class

# Integration

~~~text
Scoped ProbabilityEvidence and explicit owner determination
   ↓
Separate contingent estimate from recognized liability
   ↓
Authorized contingent view
~~~

# Scalability

Page scoped contingent with explicit budget and fixed evidence cutoff.

# Determinism

Freeze exact identifiers, owner versions and original digest before comparing evidence.

# Resource safety

Require current authorization to dereference scoped records; avoid foreign disclosures.

# Errors

EvidenceMissing or RevisionConflict preserves prior contingent and scoped history.

# Serialization

Versioned scope, ProbabilityEvidence and explicit owner determination, observation provenance and explicit outcome status.

# Testing

**Proposed; NotRun.** Legacy USD80 estimate stays historical while qualification is blocked.
