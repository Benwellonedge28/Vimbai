<!-- Minimized audit output; planned design only, no implementation claimed. -->

# Ownership

This file owns minimized audit output at a scoped read cut.

# Does not own

This file does not own actual delivery, source mutation, payment or permission issuance.

# Invariants

Revoked recipient sees no cached report metadata while authorized reviewer retains minimum audit.

# Integration

~~~text
Qualified data owner evidence
   ↓
Minimized audit output
   ↓
Authorized reviewer or projection reader
~~~

# Scalability

Read scoped audit contract entries through stable indexed pages without widening query scope.

# Determinism

Pin evidence cut, owner IDs and applicable edition before reproducing minimized audit output.

# Resource safety

Present incomplete or revoked results without exposing source metadata or changing owner state.

# Errors

IncompleteAuditContractEvidence, WrongScope.

# Serialization

Encode immutable owner references, observation cut and typed evidence state separately from display values.

# Testing

**Proposed; NotRun.** Synthetic: Revoked recipient sees no cached report metadata while authorized reviewer retains minimum audit. Confirm no external send or owner mutation.
