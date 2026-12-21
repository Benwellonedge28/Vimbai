# Ownership

This file owns typed attempt status.

Exact planned placement: [pinned master](../../../NOTIFICATIONS-DESIGN.md) at source line 1300; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own independent accounting, settlement, disclosure or consumer effects outside its lane.

# Invariants

Revision 75 source evidence: Planned module; absent at the pin. NOTIFICATIONS-DESIGN.md line 1300 specifies src/delivery/attempts/attempt_outcome.rs.

Required behavior: Keep rejected, definitely failed, accepted and unknown distinct before retry/fallback.

Revision 65 source observation at 2187ba166dcc (blob b0a1385ab7061f955e4c91fdcafaa000cda3c3d8): Planned module named on line 1300 of the pinned master; no implementation at this path.
Proposed qualified behavior: Return safely redacted queue/transport/unknown stage, never assert verified receipt from provider accept.

Reconciliation rule: A supplied attempt outcome record distinguishes transport acceptance observation from recipient confirmation status.

# Integration

```text
authorized scoped connector or event evidence
   ↓
typed attempt status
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

Historical case `ECX06` (NotRun), exact verified [cross-Book acceptance catalogue](../../../../books/PROFILE-ACCEPTANCE.md) line 1429; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): Read fictional attempt A1 marked transport accepted with no recipient confirmation; report these distinct states.

Proposed acceptance IDs ECX06, ECX12 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

IN75-06 (NotRun): Provider call times out after a possible send and fallback channel has lower confidentiality. Expected: Keep outcome unknown and reconcile the same attempt. Do not fallback until independently authorized and safe to avoid duplicates.


---

**Planned file contract; NotRun.** src/delivery/attempts/attempt_outcome.rs is named in **rust/crates/platform/notifications/NOTIFICATIONS-DESIGN.md**, line 1300. No Rust implementation exists at the pinned path.


### Revision 75: Attempt Outcome For Notifications

**Planned; NotRun.** `src/delivery/attempts/attempt_outcome.rs` is absent from `2187ba166dcc`; see [NOTIFICATIONS-DESIGN.md](../../../NOTIFICATIONS-DESIGN.md), pinned blob `b0a1385ab7061f955e4c91fdcafaa000cda3c3d8`, line 1300.

Keep rejected, definitely failed, accepted and unknown distinct before retry/fallback.

Acceptance: IN75-06 (NotRun): Provider call times out after a possible send and fallback channel has lower confidentiality. Expected: Keep outcome unknown and reconcile the same attempt. Do not fallback until independently authorized and safe to avoid duplicates.
