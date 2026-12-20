<!-- Materialisation plan state; planned design only, no implementation claimed. -->

# Ownership

This file owns materialisation plan state at a scoped read cut.

# Does not own

This file does not own actual delivery, source mutation, payment or permission issuance.

# Invariants

A proposed plan is not query execution or proof of verified zero.

# Integration

~~~text
Qualified data owner evidence
   ↓
Materialisation plan state
   ↓
Authorized reviewer or projection reader
~~~

# Scalability

Read scoped plan entries through stable indexed pages without widening query scope.

# Determinism

Pin evidence cut, owner IDs and applicable edition before reproducing materialisation plan state.

# Resource safety

Present incomplete or revoked results without exposing source metadata or changing owner state.

# Errors

IncompletePlanEvidence, WrongScope.

# Serialization

Encode immutable owner references, observation cut and typed evidence state separately from display values.

# Testing

**Proposed; NotRun.** Synthetic: A proposed plan is not query execution or proof of verified zero. Confirm no external send or owner mutation.
