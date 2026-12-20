<!-- Versioned dataset owner binding; planned design only, no implementation claimed. -->

# Ownership

This file owns versioned dataset owner binding at a scoped read cut.

# Does not own

This file does not own actual delivery, source mutation, payment or permission issuance.

# Invariants

Owner scope remains frozen for each version across migration.

# Integration

~~~text
Qualified data owner evidence
   ↓
Versioned dataset owner binding
   ↓
Authorized reviewer or projection reader
~~~

# Scalability

Read scoped version entries through stable indexed pages without widening query scope.

# Determinism

Pin evidence cut, owner IDs and applicable edition before reproducing versioned dataset owner binding.

# Resource safety

Present incomplete or revoked results without exposing source metadata or changing owner state.

# Errors

IncompleteVersionEvidence, WrongScope.

# Serialization

Encode immutable owner references, observation cut and typed evidence state separately from display values.

# Testing

**Proposed; NotRun.** Synthetic: Owner scope remains frozen for each version across migration. Confirm no external send or owner mutation.
