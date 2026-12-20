<!-- Request and result coverage lineage; planned design only, no implementation claimed. -->

# Ownership

This file owns request and result coverage lineage at a scoped read cut.

# Does not own

This file does not own actual delivery, source mutation, payment or permission issuance.

# Invariants

Failed page among 501 records cannot certify full output.

# Integration

~~~text
Qualified reporting owner evidence
   ↓
Request and result coverage lineage
   ↓
Authorized reviewer or projection reader
~~~

# Scalability

Read scoped report request evidence entries through stable indexed pages without widening query scope.

# Determinism

Pin evidence cut, owner IDs and applicable edition before reproducing request and result coverage lineage.

# Resource safety

Present incomplete or revoked results without exposing source metadata or changing owner state.

# Errors

IncompleteReportRequestEvidenceEvidence, WrongScope.

# Serialization

Encode immutable owner references, observation cut and typed evidence state separately from display values.

# Testing

**Proposed; NotRun.** Synthetic: Failed page among 501 records cannot certify full output. Confirm no external send or owner mutation.
