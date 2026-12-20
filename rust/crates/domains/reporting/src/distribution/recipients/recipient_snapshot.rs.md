<!-- Authorized recipient history cut; planned design only, no implementation claimed. -->

# Ownership

This file owns authorized recipient history cut at a scoped read cut.

# Does not own

This file does not own actual delivery, source mutation, payment or permission issuance.

# Invariants

Cached original recipient list withheld from revoked actor.

# Integration

~~~text
Qualified reporting owner evidence
   ↓
Authorized recipient history cut
   ↓
Authorized reviewer or projection reader
~~~

# Scalability

Read scoped recipient snapshot entries through stable indexed pages without widening query scope.

# Determinism

Pin evidence cut, owner IDs and applicable edition before reproducing authorized recipient history cut.

# Resource safety

Present incomplete or revoked results without exposing source metadata or changing owner state.

# Errors

IncompleteRecipientSnapshotEvidence, WrongScope.

# Serialization

Encode immutable owner references, observation cut and typed evidence state separately from display values.

# Testing

**Proposed; NotRun.** Synthetic: Cached original recipient list withheld from revoked actor. Confirm no external send or owner mutation.
