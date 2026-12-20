<!-- Issued edition history; planned design only, no implementation claimed. -->

# Ownership

This file owns issued edition history at a scoped read cut.

# Does not own

This file does not own actual delivery, source mutation, payment or permission issuance.

# Invariants

Keep R1 receipt and immutable bytes distinct from R2 preview.

# Integration

~~~text
Qualified reporting owner evidence
   ↓
Issued edition history
   ↓
Authorized reviewer or projection reader
~~~

# Scalability

Read scoped publication history entries through stable indexed pages without widening query scope.

# Determinism

Pin evidence cut, owner IDs and applicable edition before reproducing issued edition history.

# Resource safety

Present incomplete or revoked results without exposing source metadata or changing owner state.

# Errors

IncompletePublicationHistoryEvidence, WrongScope.

# Serialization

Encode immutable owner references, observation cut and typed evidence state separately from display values.

# Testing

**Proposed; NotRun.** Synthetic: Keep R1 receipt and immutable bytes distinct from R2 preview. Confirm no external send or owner mutation.
