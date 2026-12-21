<!-- Step-level owner lineage; planned design only, no implementation claimed. -->

# Ownership

This file owns step-level owner lineage at a scoped read cut.

# Does not own

This file does not own actual delivery, source mutation, payment or permission issuance.

# Invariants

Failed foreign input step invalidates aggregate coverage.

# Integration

~~~text
Qualified data owner evidence
   ↓
Step-level owner lineage
   ↓
Authorized reviewer or projection reader
~~~

# Scalability

Read scoped step history entries through stable indexed pages without widening query scope.

# Determinism

Pin evidence cut, owner IDs and applicable edition before reproducing step-level owner lineage.

# Resource safety

Present incomplete or revoked results without exposing source metadata or changing owner state.

# Errors

IncompleteStepHistoryEvidence, WrongScope.

# Serialization

Encode immutable owner references, observation cut and typed evidence state separately from display values.

# Testing

**Proposed; NotRun.** Synthetic: Failed foreign input step invalidates aggregate coverage. Confirm no external send or owner mutation.
