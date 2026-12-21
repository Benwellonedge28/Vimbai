# Ownership

This file owns immutable endpoint history.

Exact planned location: [pinned master](../../WEBHOOKS-DESIGN.md) line 483; design only, not implementation or execution evidence.

# Does not own

This file does not own independent accounting, settlement, disclosure or consumer effects outside its lane.

# Invariants

Revision 65 source observation at 2187ba166dcc (blob 46e895a9b571d834480ba1b3e19d2498fad9e024): Planned module named on line 483 of the pinned master; no implementation at this path.
Proposed qualified behavior: Different endpoint/secret/policy creates new revision. Earlier delivery receipts cannot authorize successor recipient or new digest.

Reconciliation rule: Endpoint revision identifies the exact descriptor edition to which historical observations refer.

# Integration

```text
authorized scoped connector or event evidence
   ↓
immutable endpoint history
   ↓
qualified consumer or delivery boundary
```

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

Historical named case `ECX13` (NotRun), verified [catalogue](../../../books/PROFILE-ACCEPTANCE.md) line 1436.

File-specific proposed acceptance (NotRun): A historical record refers to E1 edition 3 while edition 4 is current; projection retains edition 3.

Proposed acceptance IDs ECX13, ECX14 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

**Planned file contract; NotRun.** src/endpoints/endpoint_revision.rs is named in **rust/crates/platform/webhooks/WEBHOOKS-DESIGN.md**, line 483. No Rust implementation exists at the pinned path.
