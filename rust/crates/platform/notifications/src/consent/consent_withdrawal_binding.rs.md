# Ownership

This file owns current state at final fence.

Exact planned placement: [pinned master](../../NOTIFICATIONS-DESIGN.md) at source line 1561; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own independent accounting, settlement, disclosure or consumer effects outside its lane.

# Invariants

Revision 75 source evidence: Planned module; absent at the pin. NOTIFICATIONS-DESIGN.md line 1561 specifies src/consent/consent_withdrawal_binding.rs.

Required behavior: Recheck current withdrawal prior to dispatch; keep prior verified historical delivery receipts.

Revision 65 source observation at 2187ba166dcc (blob b0a1385ab7061f955e4c91fdcafaa000cda3c3d8): Planned module named on line 1561 of the pinned master; no implementation at this path.
Proposed qualified behavior: Synchronize observed revocation at egress, suppress staged not sent, leave past proof immutable with qualified unknown class.

Reconciliation rule: A withdrawal observation retains original consent reference and supplied current eligibility status separately from pending local descriptor history.

# Integration

```text
authorized scoped connector or event evidence
   ↓
current state at final fence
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

Historical case `ECX11` (NotRun), exact verified [cross-Book acceptance catalogue](../../../books/PROFILE-ACCEPTANCE.md) line 1434; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): Read fictional staged reminder N1 and current withdrawal observation W1; preserve both references and report delivery ineligible.

Proposed acceptance IDs ECX05, ECX11 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

IN75-07 (NotRun): An invite reaches expiry or is revoked between queue and eventual receipt. Expected: Recheck before send and acceptance; no grant after expiry/revocation. Preserve qualified notice history.


---

**Planned file contract; NotRun.** src/consent/consent_withdrawal_binding.rs is named in **rust/crates/platform/notifications/NOTIFICATIONS-DESIGN.md**, line 1561. No Rust implementation exists at the pinned path.


### Revision 75: Consent Withdrawal Binding For Notifications

**Planned; NotRun.** `src/consent/consent_withdrawal_binding.rs` is absent from `2187ba166dcc`; see [NOTIFICATIONS-DESIGN.md](../../NOTIFICATIONS-DESIGN.md), pinned blob `b0a1385ab7061f955e4c91fdcafaa000cda3c3d8`, line 1561.

Recheck current withdrawal prior to dispatch; keep prior verified historical delivery receipts.

Acceptance: IN75-07 (NotRun): An invite reaches expiry or is revoked between queue and eventual receipt. Expected: Recheck before send and acceptance; no grant after expiry/revocation. Preserve qualified notice history.
