<!-- Contiguous event watermark; planned design only, no implementation claimed. -->

# Ownership

This file owns contiguous event watermark at a scoped read cut.

# Does not own

This file does not own actual delivery, source mutation, payment or permission issuance.

# Invariants

Event9 before8 does not advance completed cut to9.

# Integration

~~~text
Qualified reporting owner evidence
   ↓
Contiguous event watermark
   ↓
Authorized reviewer or projection reader
~~~

# Scalability

Read scoped projection watermark entries through stable indexed pages without widening query scope.

# Determinism

Pin evidence cut, owner IDs and applicable edition before reproducing contiguous event watermark.

# Resource safety

Present incomplete or revoked results without exposing source metadata or changing owner state.

# Errors

IncompleteProjectionWatermarkEvidence, WrongScope.

# Serialization

Encode immutable owner references, observation cut and typed evidence state separately from display values.

# Testing

**Proposed; NotRun.** Synthetic: Event9 before8 does not advance completed cut to9. Confirm no external send or owner mutation.
