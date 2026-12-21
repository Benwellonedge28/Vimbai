<!-- Independent financial proof slots; planned design only, no implementation claimed. -->

# Ownership

This file owns verify exact source in role-specific domains.

# Does not own

This file does not own substituting draft proxy for posting.

# Invariants

Six accepted at USD2.50 yields USD15 eligible draft; Accounting approval and draft journal don't establish posting.

# Integration

~~~text
Scoped exact source facts and independent owner receipts
   ↓
Independent financial proof slots
   ↓
Department review
~~~

# Scalability

Batch proof slots by emitter and obligation.

# Determinism

Pin each event scope, kind and revision.

# Resource safety

Do not let identical amounts qualify wrong scope.

# Errors

PostingUnverified, OwnerProofMissing.

# Serialization

Keep planned, accepted and posted references distinct.

# Testing

**Proposed; NotRun.** Withhold posting receipt and remain unverified.
