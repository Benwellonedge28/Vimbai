<!-- Partition event identity conflict; planned design only, no implementation claimed. -->

# Ownership

This file owns classify mutually incompatible same-key observations.

# Does not own

This file does not own choosing a global winner by arrival.

# Invariants

One durable original by scoped ID/digest; changed value under same key quarantined for review.

# Integration

~~~text
Two scoped event facts from partition reconciliation
   ↓
Partition event identity conflict
   ↓
Projection verifier
~~~

# Scalability

Page bounded conflict sets.

# Determinism

Pin partition epoch and actual accepted source proof.

# Resource safety

Do not replace original committed value.

# Errors

ConflictingEventIdentity.

# Serialization

Retain conflict reason and admissible receipt separately.

# Testing

**Proposed; NotRun.** Import alternate payload under same ID; original remains.
