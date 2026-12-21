# Ownership

This file owns scoped consent evaluation.

Exact planned placement: [pinned master](../../NOTIFICATIONS-DESIGN.md) at source line 1562; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own independent accounting, settlement, disclosure or consumer effects outside its lane.

# Invariants

Revision 75 source evidence: Planned module; absent at the pin. NOTIFICATIONS-DESIGN.md line 1562 specifies src/consent/communication_eligibility.rs.

Required behavior: Distinguish eligible in-app, optional push, and prohibited external send.

Revision 65 source observation at 2187ba166dcc (blob b0a1385ab7061f955e4c91fdcafaa000cda3c3d8): Planned module named on line 1562 of the pinned master; no implementation at this path.
Proposed qualified behavior: Return entitled, explicitly barred or unresolved by owner attestation; conflicts block and no fallback bypass.

Reconciliation rule: Communication eligibility metadata preserves competing policy edition observations without selecting a substitute recipient scope.

# Integration

```text
authorized scoped connector or event evidence
   ↓
scoped consent evaluation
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

Historical case `ECX13` (NotRun), exact verified [cross-Book acceptance catalogue](../../../books/PROFILE-ACCEPTANCE.md) line 1436; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): Read fictional policy revisions A and B with conflicting supplied eligibility statuses; present both and unresolved eligibility, no communication.

Proposed acceptance IDs ECX05, ECX13 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

IN75-09 (NotRun): Push is disabled, the inbox entry remains eligible, and device later reconnects. Expected: Preserve authorized inbox without bypassing consent or treating resumed sync as read or delivery.


---

**Planned file contract; NotRun.** src/consent/communication_eligibility.rs is named in **rust/crates/platform/notifications/NOTIFICATIONS-DESIGN.md**, line 1562. No Rust implementation exists at the pinned path.


### Revision 75: Communication Eligibility For Notifications

**Planned; NotRun.** `src/consent/communication_eligibility.rs` is absent from `2187ba166dcc`; see [NOTIFICATIONS-DESIGN.md](../../NOTIFICATIONS-DESIGN.md), pinned blob `b0a1385ab7061f955e4c91fdcafaa000cda3c3d8`, line 1562.

Distinguish eligible in-app, optional push, and prohibited external send.

Acceptance: IN75-09 (NotRun): Push is disabled, the inbox entry remains eligible, and device later reconnects. Expected: Preserve authorized inbox without bypassing consent or treating resumed sync as read or delivery.
