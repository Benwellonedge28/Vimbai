# Ownership

This file owns safe suppression decisions.

Exact planned placement: [pinned master](../../NOTIFICATIONS-DESIGN.md) at source line 1703; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own independent accounting, settlement, disclosure or consumer effects outside its lane.

# Invariants

Revision 65 source observation at 2187ba166dcc (blob b0a1385ab7061f955e4c91fdcafaa000cda3c3d8): Planned module named on line 1703 of the pinned master; no implementation at this path.
Proposed qualified behavior: Distinguish revoked, snoozed, exhausted and actor conflict before sending, retain only permitted metadata.

Reconciliation rule: A suppression reason observation preserves the declared local resource condition and records outstanding status separately from delivery claims.

# Integration

```text
authorized scoped connector or event evidence
   ↓
safe suppression decisions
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

Historical case `ECX12` (NotRun), exact verified [cross-Book acceptance catalogue](../../../books/PROFILE-ACCEPTANCE.md) line 1435; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): Read fictional N1 with supplied quota-exhausted suppression observation and no receipt; show reason and result unresolved.

Proposed acceptance IDs ECX05, ECX12, ECX13 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

**Planned file contract; NotRun.** src/suppression/suppression_reason.rs is named in **rust/crates/platform/notifications/NOTIFICATIONS-DESIGN.md**, line 1703. No Rust implementation exists at the pinned path.
