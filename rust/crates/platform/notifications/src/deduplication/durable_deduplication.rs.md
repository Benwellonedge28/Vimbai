# Ownership

This file owns same effect guarded across workers.

Exact planned placement: [pinned master](../../NOTIFICATIONS-DESIGN.md) at source line 1686; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own independent accounting, settlement, disclosure or consumer effects outside its lane.

# Invariants

Revision 65 source observation at 2187ba166dcc (blob b0a1385ab7061f955e4c91fdcafaa000cda3c3d8): Planned module named on line 1686 of the pinned master; no implementation at this path.
Proposed qualified behavior: Persist stable event linkage and logical send state within owner boundary. Bounded memory can optimize but not qualify effectively-once.

Reconciliation rule: A restored local notification history record does not prove original downstream effect when its independent receipt reference is missing.

# Integration

```text
authorized scoped connector or event evidence
   ↓
same effect guarded across workers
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

Historical case `ECX16` (NotRun), exact verified [cross-Book acceptance catalogue](../../../books/PROFILE-ACCEPTANCE.md) line 1439; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): Read fictional restored history N1 with original receipt absent; show original identity and effect unknown, no rerun.

Proposed acceptance IDs ECX04, ECX16 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

**Planned file contract; NotRun.** src/deduplication/durable_deduplication.rs is named in **rust/crates/platform/notifications/NOTIFICATIONS-DESIGN.md**, line 1686. No Rust implementation exists at the pinned path.
