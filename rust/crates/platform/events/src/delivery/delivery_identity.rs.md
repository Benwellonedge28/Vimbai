# Ownership

This file owns logical delivery per subscription.

Exact planned placement: [pinned master](../../PLATFORM-EVENTS-DESIGN.md) at source line 1094; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own independent accounting, settlement, disclosure or consumer effects outside its lane.

# Invariants

Revision 65 source observation at 2187ba166dcc (blob 9e033c9dad740249b8b8c75c785a9fa5d5255c5f): Planned module named on line 1094 of the pinned master; no implementation at this path.
Proposed qualified behavior: Key event, authorized subscription revision and delivery generation. Different attempts preserve logical reference.


Revision 89: Bind event and subscription plus logical generation; retry changes attempt ID, not delivery ID.
Reconciliation rule: A delivery identifier binds to the recorded event relationship without proving receipt or processing.

# Integration

```text
authorized scoped connector or event evidence
   ↓
logical delivery per subscription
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

Historical named case `EV89-04` (NotRun), exact verified owner master line 3665; [owner master](../../PLATFORM-EVENTS-DESIGN.md).

File-specific proposed acceptance (NotRun): Read fictional event E1 with delivery D1 and no processing observation; expose D1→E1 and processing unknown.

Proposed acceptance IDs ECX01, ECX04 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

EV89-04 (NotRun), defined in the [owning master](../../PLATFORM-EVENTS-DESIGN.md). Assert both the qualified transition and no change to the protected effect when verification fails.


---

**Planned file contract; NotRun.** src/delivery/delivery_identity.rs is named in **rust/crates/platform/events/PLATFORM-EVENTS-DESIGN.md**, line 1094. No Rust implementation exists at the pinned path.
