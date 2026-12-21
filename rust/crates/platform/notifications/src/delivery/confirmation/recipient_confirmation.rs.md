# Ownership

This file owns recipient event not financial proof.

Exact planned placement: [pinned master](../../../NOTIFICATIONS-DESIGN.md) at source line 1308; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own independent accounting, settlement, disclosure or consumer effects outside its lane.

# Invariants

Revision 75 source evidence: Planned module; absent at the pin. NOTIFICATIONS-DESIGN.md line 1308 specifies src/delivery/confirmation/recipient_confirmation.rs.

Required behavior: Document recipient read/confirmation separately from alert lifecycle and membership acceptance.

Revision 65 source observation at 2187ba166dcc (blob b0a1385ab7061f955e4c91fdcafaa000cda3c3d8): Planned module named on line 1308 of the pinned master; no implementation at this path.
Proposed qualified behavior: Bind scoped route/recipient, keep read/received/acknowledged distinct and never promote external payer or transaction status.

Reconciliation rule: Recipient confirmation metadata retains original recipient result reference separately from provider-submission observation.

# Integration

```text
authorized scoped connector or event evidence
   ↓
recipient event not financial proof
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

File-specific proposed acceptance (NotRun): Read fictional reminder N1 with provider acceptance observation and absent recipient confirmation; show both states distinctly.

Proposed acceptance IDs ECX06, ECX09 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

IN75-10 (NotRun): A notice is read while the related alert occurrence persists or its invite is still unaccepted. Expected: Read, alert acknowledgement, alert closure and membership activation remain independent evidence.


---

**Planned file contract; NotRun.** src/delivery/confirmation/recipient_confirmation.rs is named in **rust/crates/platform/notifications/NOTIFICATIONS-DESIGN.md**, line 1308. No Rust implementation exists at the pinned path.


### Revision 75: Recipient Confirmation For Notifications

**Planned; NotRun.** `src/delivery/confirmation/recipient_confirmation.rs` is absent from `2187ba166dcc`; see [NOTIFICATIONS-DESIGN.md](../../../NOTIFICATIONS-DESIGN.md), pinned blob `b0a1385ab7061f955e4c91fdcafaa000cda3c3d8`, line 1308.

Document recipient read/confirmation separately from alert lifecycle and membership acceptance.

Acceptance: IN75-10 (NotRun): A notice is read while the related alert occurrence persists or its invite is still unaccepted. Expected: Read, alert acknowledgement, alert closure and membership activation remain independent evidence.
