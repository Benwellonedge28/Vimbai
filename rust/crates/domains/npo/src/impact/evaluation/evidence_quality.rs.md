<!-- Impact evaluation evidence quality; planned design only, no implementation claimed. -->

# Ownership

This file owns qualifying evaluation completeness independently of report approval.

# Does not own

This file does not own authorizing publication or external acceptance.

# Invariants

Approval of aggregate report does not prove sufficient observations or donor delivery. Missing evidence remains an explicit limitation.

# Integration

~~~text
Evaluation evidence and coverage criteria
   ↓
Impact evaluation evidence quality
   ↓
Impact report qualification
~~~

# Scalability

Stream coverage manifests and page failed checks.

# Determinism

Pin criteria edition and source cutoff.

# Resource safety

Do not surface participant identities in public quality notes.

# Errors

IncompleteCoverage, UnverifiedSource and EvidenceMismatch differ.

# Serialization

Keep evaluated population, observed coverage, quality and report approval separate.

# Testing

**Proposed; NotRun.** Approve aggregate with no source observations; no verified zero or donor delivery may be inferred.
