# Ownership

This file owns logical delivery identity guard.

Exact planned placement: [pinned master](../../WEBHOOKS-DESIGN.md) at source line 1271; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own independent accounting, settlement, disclosure or consumer effects outside its lane.

# Invariants

Revision 65 source observation at 2187ba166dcc (blob 46e895a9b571d834480ba1b3e19d2498fad9e024): Planned module named on line 1271 of the pinned master; no implementation at this path.
Proposed qualified behavior: Bind event, verified endpoint, subscription revision and disclosure generation. Attempts do not create another logical business effect.


Revision 89: Enforce transactional uniqueness for event-scope/subscription/generation so concurrent planners cannot create two logical rows.
Reconciliation rule: Local observed history distinguishes recorded delivery identities rather than merging similarly labeled entries.

# Integration

```text
authorized scoped connector or event evidence
   ↓
logical delivery identity guard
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

Historical named case `EV89-11` (NotRun), exact verified owner master line 2953; [owner master](../../WEBHOOKS-DESIGN.md).

File-specific proposed acceptance (NotRun): Read synthetic delivery D1 and D2 both named Reminder, with different IDs; preserve both.

Proposed acceptance IDs ECX01, ECX04 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

EV89-11 (NotRun), defined in the [owning master](../../WEBHOOKS-DESIGN.md). Assert both the qualified transition and no change to the protected effect when verification fails.


---

**Planned file contract; NotRun.** src/idempotency/delivery_uniqueness.rs is named in **rust/crates/platform/webhooks/WEBHOOKS-DESIGN.md**, line 1271. No Rust implementation exists at the pinned path.
