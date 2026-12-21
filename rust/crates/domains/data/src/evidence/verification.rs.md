<!-- Verification decision provenance; planned design only, no implementation claimed. -->

# Ownership

This file owns verification decision provenance at a scoped read cut.

# Does not own

This file does not own actual delivery, source mutation, payment or permission issuance.

# Invariants

Keep mismatched tenant reason rather than merely logging checksum success.

# Integration

~~~text
Qualified data owner evidence
   ↓
Verification decision provenance
   ↓
Authorized reviewer or projection reader
~~~

# Scalability

Read scoped verification entries through stable indexed pages without widening query scope.

# Determinism

Pin evidence cut, owner IDs and applicable edition before reproducing verification decision provenance.

# Resource safety

Present incomplete or revoked results without exposing source metadata or changing owner state.

# Errors

IncompleteVerificationEvidence, WrongScope.

# Serialization

Encode immutable owner references, observation cut and typed evidence state separately from display values.

# Testing

**Proposed; NotRun.** Synthetic: Keep mismatched tenant reason rather than merely logging checksum success. Confirm no external send or owner mutation.
