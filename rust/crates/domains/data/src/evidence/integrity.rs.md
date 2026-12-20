<!-- Integrity and scope evidence split; planned design only, no implementation claimed. -->

# Ownership

This file owns integrity and scope evidence split at a scoped read cut.

# Does not own

This file does not own actual delivery, source mutation, payment or permission issuance.

# Invariants

Checksum success cannot hide wrong-tenant input.

# Integration

~~~text
Qualified data owner evidence
   ↓
Integrity and scope evidence split
   ↓
Authorized reviewer or projection reader
~~~

# Scalability

Read scoped integrity entries through stable indexed pages without widening query scope.

# Determinism

Pin evidence cut, owner IDs and applicable edition before reproducing integrity and scope evidence split.

# Resource safety

Present incomplete or revoked results without exposing source metadata or changing owner state.

# Errors

IncompleteIntegrityEvidence, WrongScope.

# Serialization

Encode immutable owner references, observation cut and typed evidence state separately from display values.

# Testing

**Proposed; NotRun.** Synthetic: Checksum success cannot hide wrong-tenant input. Confirm no external send or owner mutation.
