<!-- Scoped dataset registration view; planned design only, no implementation claimed. -->

# Ownership

This file owns scoped dataset registration view at a scoped read cut.

# Does not own

This file does not own actual delivery, source mutation, payment or permission issuance.

# Invariants

Equal display names under two owner scopes preserve independent IDs.

# Integration

~~~text
Qualified data owner evidence
   ↓
Scoped dataset registration view
   ↓
Authorized reviewer or projection reader
~~~

# Scalability

Read scoped dataset entries through stable indexed pages without widening query scope.

# Determinism

Pin evidence cut, owner IDs and applicable edition before reproducing scoped dataset registration view.

# Resource safety

Present incomplete or revoked results without exposing source metadata or changing owner state.

# Errors

IncompleteDatasetEvidence, WrongScope.

# Serialization

Encode immutable owner references, observation cut and typed evidence state separately from display values.

# Testing

**Proposed; NotRun.** Synthetic: Equal display names under two owner scopes preserve independent IDs. Confirm no external send or owner mutation.
