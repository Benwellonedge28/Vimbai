<!-- Conversion version lineage; planned design only, no implementation claimed. -->

# Ownership

This file owns conversion version lineage at a scoped read cut.

# Does not own

This file does not own actual delivery, source mutation, payment or permission issuance.

# Invariants

Qualified USD220 display retains quote and original USD100 plus EUR100.

# Integration

~~~text
Qualified reporting owner evidence
   ↓
Conversion version lineage
   ↓
Authorized reviewer or projection reader
~~~

# Scalability

Read scoped calculation version evidence entries through stable indexed pages without widening query scope.

# Determinism

Pin evidence cut, owner IDs and applicable edition before reproducing conversion version lineage.

# Resource safety

Present incomplete or revoked results without exposing source metadata or changing owner state.

# Errors

IncompleteCalculationVersionEvidenceEvidence, WrongScope.

# Serialization

Encode immutable owner references, observation cut and typed evidence state separately from display values.

# Testing

**Proposed; NotRun.** Synthetic: Qualified USD220 display retains quote and original USD100 plus EUR100. Confirm no external send or owner mutation.
