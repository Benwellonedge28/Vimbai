# Ownership

This file owns approved cross-source context.

Exact planned placement: [pinned master](../../NOTIFICATIONS-DESIGN.md) at source line 1283; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own independent accounting, settlement, disclosure or consumer effects outside its lane.

# Invariants

Revision 65 source observation at 2187ba166dcc (blob b0a1385ab7061f955e4c91fdcafaa000cda3c3d8): Planned module named on line 1283 of the pinned master; no implementation at this path.
Proposed qualified behavior: Accept scoped event/recipient and effect class; ensure privacy category and native approved channel preserved, not inferred from provider labels.

Reconciliation rule: A delivery context descriptor retains declared Book/provider references separately from equal local record values and supplied access scope.

# Integration

```text
authorized scoped connector or event evidence
   ↓
approved cross-source context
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

Historical case `ECX08` (NotRun), exact verified [cross-Book acceptance catalogue](../../../books/PROFILE-ACCEPTANCE.md) line 1431; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): Two fictional local reminder records share amount but differ Book/provider IDs; preserve independent original identities, no merge.

Proposed acceptance IDs ECX05, ECX08 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

**Planned file contract; NotRun.** src/delivery/delivery_context.rs is named in **rust/crates/platform/notifications/NOTIFICATIONS-DESIGN.md**, line 1283. No Rust implementation exists at the pinned path.
