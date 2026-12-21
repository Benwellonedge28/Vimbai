<!-- Publication evidence read model; planned design only, no implementation claimed. -->

# Ownership

This file owns publication evidence read model at a scoped read cut.

# Does not own

This file does not own actual delivery, source mutation, payment or permission issuance.

# Invariants

Changed bytes cannot inherit the predecessor issuance evidence.

# Integration

~~~text
Qualified reporting owner evidence
   ↓
Publication evidence read model
   ↓
Authorized reviewer or projection reader
~~~

# Scalability

Read scoped publication evidence entries through stable indexed pages without widening query scope.

# Determinism

Pin evidence cut, owner IDs and applicable edition before reproducing publication evidence read model.

# Resource safety

Present incomplete or revoked results without exposing source metadata or changing owner state.

# Errors

IncompletePublicationEvidenceEvidence, WrongScope.

# Serialization

Encode immutable owner references, observation cut and typed evidence state separately from display values.

# Testing

**Proposed; NotRun.** Synthetic: Changed bytes cannot inherit the predecessor issuance evidence. Confirm no external send or owner mutation.
