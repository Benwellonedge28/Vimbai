<!-- Record-owner provenance projection; planned design only, no implementation claimed. -->

# Ownership

This file owns record-owner provenance projection at a scoped read cut.

# Does not own

This file does not own actual delivery, source mutation, payment or permission issuance.

# Invariants

Unrelated tenant evidence cannot be substituted to complete a matched manifest.

# Integration

~~~text
Qualified data owner evidence
   ↓
Record-owner provenance projection
   ↓
Authorized reviewer or projection reader
~~~

# Scalability

Read scoped provenance entries through stable indexed pages without widening query scope.

# Determinism

Pin evidence cut, owner IDs and applicable edition before reproducing record-owner provenance projection.

# Resource safety

Present incomplete or revoked results without exposing source metadata or changing owner state.

# Errors

IncompleteProvenanceEvidence, WrongScope.

# Serialization

Encode immutable owner references, observation cut and typed evidence state separately from display values.

# Testing

**Proposed; NotRun.** Synthetic: Unrelated tenant evidence cannot be substituted to complete a matched manifest. Confirm no external send or owner mutation.
