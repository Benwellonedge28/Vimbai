<!-- Narrative source distinction; planned design only, no implementation claimed. -->

# Ownership

This file owns narrative source distinction at a scoped read cut.

# Does not own

This file does not own actual delivery, source mutation, payment or permission issuance.

# Invariants

Narrative cannot call dispatched units accepted or verified assurance.

# Integration

~~~text
Qualified reporting owner evidence
   ↓
Narrative source distinction
   ↓
Authorized reviewer or projection reader
~~~

# Scalability

Read scoped narrative provenance entries through stable indexed pages without widening query scope.

# Determinism

Pin evidence cut, owner IDs and applicable edition before reproducing narrative source distinction.

# Resource safety

Present incomplete or revoked results without exposing source metadata or changing owner state.

# Errors

IncompleteNarrativeProvenanceEvidence, WrongScope.

# Serialization

Encode immutable owner references, observation cut and typed evidence state separately from display values.

# Testing

**Proposed; NotRun.** Synthetic: Narrative cannot call dispatched units accepted or verified assurance. Confirm no external send or owner mutation.
