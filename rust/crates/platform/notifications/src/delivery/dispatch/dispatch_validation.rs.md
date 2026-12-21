# Ownership

This file owns final current recipient permission.

Exact owning design pin: [rust/crates/platform/notifications/NOTIFICATIONS-DESIGN.md:1289](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/notifications/NOTIFICATIONS-DESIGN.md#L1289).

# Does not own

This file does not own independent accounting, settlement, disclosure or consumer effects outside its lane.

# Invariants

Revision 75 source evidence: Planned module; absent at the pin. NOTIFICATIONS-DESIGN.md line 1289 specifies src/delivery/dispatch/dispatch_validation.rs.

Required behavior: Recheck authority, opt-in, expiry and invitation validity immediately before real dispatch.

Revision 65 source observation at 2187ba166dcc (blob b0a1385ab7061f955e4c91fdcafaa000cda3c3d8): Planned module named on line 1289 of the pinned master; no implementation at this path.
Proposed qualified behavior: Recheck purpose/role/channel, classify denied before egress and disclose no protected metadata.

**File-specific invariant:** Dispatch validation requires exact supported descriptor edition and independent current scope result. Missing/mismatched result blocks before provider contact.

# Integration

```text
authorized scoped connector or event evidence
   ↓
final current recipient permission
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

Proposed acceptance IDs ECX05, ECX11 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

IN75-07 (NotRun): An invite reaches expiry or is revoked between queue and eventual receipt. Expected: Recheck before send and acceptance; no grant after expiry/revocation. Preserve qualified notice history.


---

**Planned file contract; NotRun.** src/delivery/dispatch/dispatch_validation.rs is named in **rust/crates/platform/notifications/NOTIFICATIONS-DESIGN.md**, line 1289. No Rust implementation exists at the pinned path.


### Revision 75: Dispatch Validation For Notifications

**Planned; NotRun.** `src/delivery/dispatch/dispatch_validation.rs` is absent from `2187ba166dcc`; see [NOTIFICATIONS-DESIGN.md](../../../NOTIFICATIONS-DESIGN.md), pinned blob `b0a1385ab7061f955e4c91fdcafaa000cda3c3d8`, line 1289.

Recheck authority, opt-in, expiry and invitation validity immediately before real dispatch.

Acceptance: IN75-07 (NotRun): An invite reaches expiry or is revoked between queue and eventual receipt. Expected: Recheck before send and acceptance; no grant after expiry/revocation. Preserve qualified notice history.

**File-specific proposed acceptance (NotRun):** Mock notice revision 2 paired with owner report revision 1. Return mismatch and no dispatch or state change.

Original acceptance trace: `IN75-07`. This is design qualification only; execution and owner acceptance remain NotRun.
