# Ownership

This file owns authorization- and outcome-bound retry.

Exact planned placement: [pinned master](../../NOTIFICATIONS-DESIGN.md) at source line 1334; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own independent accounting, settlement, disclosure or consumer effects outside its lane.

# Invariants

Revision 75 source evidence: Planned module; absent at the pin. NOTIFICATIONS-DESIGN.md line 1334 specifies src/retry/retry_eligibility.rs.

Required behavior: Recheck permission and latest owner outcome, no blind retries of uncertain sends.

Revision 65 source observation at 2187ba166dcc (blob b0a1385ab7061f955e4c91fdcafaa000cda3c3d8): Planned module named on line 1334 of the pinned master; no implementation at this path.
Proposed qualified behavior: Transient failure alone cannot supersede quiet time/revocation, and unknown must go through receipt lookup first.

Reconciliation rule: A local eligibility observation retains original delivery identity and unresolved owner result status separately, without deciding or performing another attempt.

# Integration

```text
authorized scoped connector or event evidence
   ↓
authorization- and outcome-bound retry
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

Historical case `ECX02` (NotRun), exact verified [cross-Book acceptance catalogue](../../../books/PROFILE-ACCEPTANCE.md) line 1425; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): Read fictional D1 original response unavailable with supplied eligibility undecided; return both unresolved states and no new attempt.

Proposed acceptance IDs ECX02, ECX05 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

IN75-06 (NotRun): Provider call times out after a possible send and fallback channel has lower confidentiality. Expected: Keep outcome unknown and reconcile the same attempt. Do not fallback until independently authorized and safe to avoid duplicates.


---

**Planned file contract; NotRun.** src/retry/retry_eligibility.rs is named in **rust/crates/platform/notifications/NOTIFICATIONS-DESIGN.md**, line 1334. No Rust implementation exists at the pinned path.


### Revision 75: Retry Eligibility For Notifications

**Planned; NotRun.** `src/retry/retry_eligibility.rs` is absent from `2187ba166dcc`; see [NOTIFICATIONS-DESIGN.md](../../NOTIFICATIONS-DESIGN.md), pinned blob `b0a1385ab7061f955e4c91fdcafaa000cda3c3d8`, line 1334.

Recheck permission and latest owner outcome, no blind retries of uncertain sends.

Acceptance: IN75-06 (NotRun): Provider call times out after a possible send and fallback channel has lower confidentiality. Expected: Keep outcome unknown and reconcile the same attempt. Do not fallback until independently authorized and safe to avoid duplicates.
