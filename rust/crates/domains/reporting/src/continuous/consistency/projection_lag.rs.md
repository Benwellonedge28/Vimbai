<!-- Projection lag display; planned design only, no implementation claimed. -->

# Ownership

This file owns projection lag display at a scoped read cut.

# Does not own

This file does not own actual delivery, source mutation, payment or permission issuance.

# Invariants

Expose gap from8 while later event9 remains buffered.

# Integration

~~~text
Qualified reporting owner evidence
   ↓
Projection lag display
   ↓
Authorized reviewer or projection reader
~~~

# Scalability

Read scoped projection lag entries through stable indexed pages without widening query scope.

# Determinism

Pin evidence cut, owner IDs and applicable edition before reproducing projection lag display.

# Resource safety

Present incomplete or revoked results without exposing source metadata or changing owner state.

# Errors

IncompleteProjectionLagEvidence, WrongScope.

# Serialization

Encode immutable owner references, observation cut and typed evidence state separately from display values.

# Testing

**Proposed; NotRun.** Synthetic: Expose gap from8 while later event9 remains buffered. Confirm no external send or owner mutation.
