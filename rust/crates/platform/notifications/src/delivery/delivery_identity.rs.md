# Ownership

This file owns scoped logical notification intent.

Exact planned placement: [pinned master](../../NOTIFICATIONS-DESIGN.md) at source line 1282; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own independent accounting, settlement, disclosure or consumer effects outside its lane.

# Invariants

Revision 75 source evidence: Planned module; absent at the pin. NOTIFICATIONS-DESIGN.md line 1282 specifies src/delivery/delivery_identity.rs.

Required behavior: Use stable scoped logical delivery per recipient and channel; distinguish each attempt and safe cross-channel fallback.

Revision 65 source observation at 2187ba166dcc (blob b0a1385ab7061f955e4c91fdcafaa000cda3c3d8): Planned module named on line 1282 of the pinned master; no implementation at this path.
Proposed qualified behavior: Bind requested communication, audience/purpose, verified destination and content revision. Retrying doesn't send a new logical message.

Reconciliation rule: A delivery identity record preserves original descriptor identity and repeated observed references, distinguishing conflicting revisions explicitly.

# Integration

```text
authorized scoped connector or event evidence
   ↓
scoped logical notification intent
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

Historical case `ECX01` (NotRun), exact verified [cross-Book acceptance catalogue](../../../books/PROFILE-ACCEPTANCE.md) line 1424; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): Read fictional D1 with repeated identical recorded observation and one contradictory revision; retain stable D1 and conflict status separately.

Proposed acceptance IDs ECX01, ECX05 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

IN75-06 (NotRun): Provider call times out after a possible send and fallback channel has lower confidentiality. Expected: Keep outcome unknown and reconcile the same attempt. Do not fallback until independently authorized and safe to avoid duplicates.


---

**Planned file contract; NotRun.** src/delivery/delivery_identity.rs is named in **rust/crates/platform/notifications/NOTIFICATIONS-DESIGN.md**, line 1282. No Rust implementation exists at the pinned path.


### Revision 75: Delivery Identity For Notifications

**Planned; NotRun.** `src/delivery/delivery_identity.rs` is absent from `2187ba166dcc`; see [NOTIFICATIONS-DESIGN.md](../../NOTIFICATIONS-DESIGN.md), pinned blob `b0a1385ab7061f955e4c91fdcafaa000cda3c3d8`, line 1282.

Use stable scoped logical delivery per recipient and channel; distinguish each attempt and safe cross-channel fallback.

Acceptance: IN75-06 (NotRun): Provider call times out after a possible send and fallback channel has lower confidentiality. Expected: Keep outcome unknown and reconcile the same attempt. Do not fallback until independently authorized and safe to avoid duplicates.
