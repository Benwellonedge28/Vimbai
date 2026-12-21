# Ownership

This file owns fenced sender ownership.

Exact owning design pin: [rust/crates/platform/notifications/NOTIFICATIONS-DESIGN.md:1290](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/notifications/NOTIFICATIONS-DESIGN.md#L1290).

# Does not own

This file does not own independent accounting, settlement, disclosure or consumer effects outside its lane.

# Invariants

Revision 75 source evidence: Planned module; absent at the pin. NOTIFICATIONS-DESIGN.md line 1290 specifies src/delivery/dispatch/dispatch_claim.rs.

Required behavior: Use authoritative versioned claim with attempt identity so expired worker cannot overwrite newer outcome.

Revision 65 source observation at 2187ba166dcc (blob b0a1385ab7061f955e4c91fdcafaa000cda3c3d8): Planned module named on line 1290 of the pinned master; no implementation at this path.
Proposed qualified behavior: Claim carries generation/expiry and expected stage, no same-stage duplicates or checkpoint change by stale lease.

**File-specific invariant:** Claim metadata requires matching current original-work generation and independent qualification. Stale or unknown result blocks before dispatch.

# Integration

```text
authorized scoped connector or event evidence
   ↓
fenced sender ownership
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

Proposed acceptance IDs ECX04, ECX07 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

IN75-04 (NotRun): One multi-recipient request is retried after some inbox writes are committed. Expected: Resume durable recipient checkpoints. Intended result per recipient occurs once, and other recipients' details stay hidden.


---

**Planned file contract; NotRun.** src/delivery/dispatch/dispatch_claim.rs is named in **rust/crates/platform/notifications/NOTIFICATIONS-DESIGN.md**, line 1290. No Rust implementation exists at the pinned path.


### Revision 75: Dispatch Claim For Notifications

**Planned; NotRun.** `src/delivery/dispatch/dispatch_claim.rs` is absent from `2187ba166dcc`; see [NOTIFICATIONS-DESIGN.md](../../../NOTIFICATIONS-DESIGN.md), pinned blob `b0a1385ab7061f955e4c91fdcafaa000cda3c3d8`, line 1290.

Use authoritative versioned claim with attempt identity so expired worker cannot overwrite newer outcome.

Acceptance: IN75-04 (NotRun): One multi-recipient request is retried after some inbox writes are committed. Expected: Resume durable recipient checkpoints. Intended result per recipient occurs once, and other recipients' details stay hidden.

**File-specific proposed acceptance (NotRun):** Toy work G2 receives claim report for G1 only. Return stale refusal, pending state preserved, no send.

Original acceptance trace: `IN75-04`. This is design qualification only; execution and owner acceptance remain NotRun.
