<!-- Report definition provenance; planned design only, no implementation claimed. -->

# Ownership

This file owns report definition provenance at a scoped read cut.

# Does not own

This file does not own actual delivery, source mutation, payment or permission issuance.

# Invariants

Valid preview stays unissued; cyclic definition blocks before data read.

# Integration

~~~text
Qualified reporting owner evidence
   ↓
Report definition provenance
   ↓
Authorized reviewer or projection reader
~~~

# Scalability

Read scoped definition version evidence entries through stable indexed pages without widening query scope.

# Determinism

Pin evidence cut, owner IDs and applicable edition before reproducing report definition provenance.

# Resource safety

Present incomplete or revoked results without exposing source metadata or changing owner state.

# Errors

IncompleteDefinitionVersionEvidenceEvidence, WrongScope.

# Serialization

Encode immutable owner references, observation cut and typed evidence state separately from display values.

# Testing

**Proposed; NotRun.** Synthetic: Valid preview stays unissued; cyclic definition blocks before data read. Confirm no external send or owner mutation.
