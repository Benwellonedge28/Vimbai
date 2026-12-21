<!-- Report approval provenance; planned design only, no implementation claimed. -->

# Ownership

This file owns report approval provenance at a scoped read cut.

# Does not own

This file does not own actual delivery, source mutation, payment or permission issuance.

# Invariants

R1 approval cannot authorize changed R2 content.

# Integration

~~~text
Qualified reporting owner evidence
   ↓
Report approval provenance
   ↓
Authorized reviewer or projection reader
~~~

# Scalability

Read scoped approval evidence entries through stable indexed pages without widening query scope.

# Determinism

Pin evidence cut, owner IDs and applicable edition before reproducing report approval provenance.

# Resource safety

Present incomplete or revoked results without exposing source metadata or changing owner state.

# Errors

IncompleteApprovalEvidenceEvidence, WrongScope.

# Serialization

Encode immutable owner references, observation cut and typed evidence state separately from display values.

# Testing

**Proposed; NotRun.** Synthetic: R1 approval cannot authorize changed R2 content. Confirm no external send or owner mutation.
