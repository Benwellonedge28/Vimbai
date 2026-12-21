<!-- Publication Identity; planned design only, no implementation claimed. -->

# Ownership

This file owns scoped immutable event key. The pinned owner design declares `src/publication/publication_identity.rs` at line 694.

# Does not own

This file does not own independent accounting, settlement, disclosure or consumer effects outside its lane.

# Invariants

Revision 65 source observation at 2187ba166dcc (blob 9e033c9dad740249b8b8c75c785a9fa5d5255c5f): Planned module named on line 694 of the pinned master; no implementation at this path. Proposed qualified behavior: Use stable original logical identity plus digest; equivalent retry returns prior and changed content conflicts. Revision 89: Derive logical identity from authoritative source operation, scope and occurrence discriminator; retry transport cannot choose a new event ID.

# Integration

~~~text
authorized scoped connector or event evidence
   ↓
Publication Identity
   ↓
qualified consumer or delivery boundary
~~~

# Scalability

No semantic limit is imposed on eligible observations or deliveries. Bound storage, processing and retransmission explicitly without silent truncation.

# Determinism

Pin stable identity, effective policy, payload type, version and ordering.

# Resource safety

Use Safe Rust, checked bounds, backpressure and active generation fencing.

# Errors

Distinguish invalid, unauthorized, conflict, incomplete and unknown outcome.

# Serialization

Encode scoped producer, intent and audience identities, policy/version, digest, generation and independent receipt/outcome class.

# Testing

**Proposed; NotRun.** Given Submit one committed source event twice with the same key and digest, then submit changed content with that key. Expected: Return the first publication receipt twice; changed content yields conflict and the logical event count remains one. Observe this boundary separately: Revision 65 source observation at 2187ba166dcc (blob 9e033c9dad740249b8b8c75c785a9fa5d5255c5f): Planned module named on line 694 of the pinned master; no implementation at this path. Proposed qualified behavior: Use stable original logical identity plus digest; equivalent retry returns prior and changed content conflicts. Revision 89: Derive logical identity from authoritative source operation, scope and occurrence discriminator; retry transport cannot choose a new event ID.
