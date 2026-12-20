<!-- Edition comparison evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns edition comparison evidence at a scoped read cut.

# Does not own

This file does not own actual delivery, source mutation, payment or permission issuance.

# Invariants

Retain exact original R1 for its authorized audience after R2 preview.

# Integration

~~~text
Qualified reporting owner evidence
   ↓
Edition comparison evidence
   ↓
Authorized reviewer or projection reader
~~~

# Scalability

Read scoped revision evidence entries through stable indexed pages without widening query scope.

# Determinism

Pin evidence cut, owner IDs and applicable edition before reproducing edition comparison evidence.

# Resource safety

Present incomplete or revoked results without exposing source metadata or changing owner state.

# Errors

IncompleteRevisionEvidenceEvidence, WrongScope.

# Serialization

Encode immutable owner references, observation cut and typed evidence state separately from display values.

# Testing

**Proposed; NotRun.** Synthetic: Retain exact original R1 for its authorized audience after R2 preview. Confirm no external send or owner mutation.
