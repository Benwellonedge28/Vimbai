# Ownership

This file owns recipient reference for Alerts.

Exact owning design pin: [rust/crates/platform/alerts/ALERTS-DESIGN.md:1388](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/alerts/ALERTS-DESIGN.md#L1388).

# Does not own

This file does not own source-domain correction, channel receipt, membership, financial posting or event transport.

# Invariants

Planned module; absent at the pin. ALERTS-DESIGN.md line 1388 specifies src/notification_binding/recipient_reference.rs.

Required behavior: Reference current allowed recipient; escalation and assignment are not authority bypasses.

**File-specific invariant:** Recipient reference remains opaque and scoped to exact alert/notice revision. Missing current independent recipient qualification prevents routing or private information release.

# Integration

```text
qualified event, observation or authorised monitoring rule
   ↓
recipient reference for Alerts
   ↓
authorised alert participant or Notifications
```

# Scalability

No semantic limit is imposed on retained history, recipient, invitation or occurrence counts. Use stable pagination, explicit budgets and typed partial outcomes.

# Determinism

Freeze scope, evidence cut, version and ordering. Replays deduplicate by logical identity without changing qualification.

# Resource safety

Safe Rust only. Bound payload/working memory, accounts and queues. Cancellation preserves durable outcomes and minimum authorized evidence.

# Errors

Distinguish invalid scope, expired, unavailable, conflict and unknown outcome. Never leak private links, advice, credentials or unrelated recipients.

# Serialization

Version evidence and bind originating scope, recipient/occurrence and prior revision. Project only allowed fields; do not serialize key or redemption secrets.

# Testing

IN75-14 (NotRun): Escalation timer and human acknowledgement race, or assigned party loses access. Expected: Use authoritative revision guard, preserve actual outcome and route only to currently eligible audience without granting access.


---



### Revision 75: Recipient Reference For Alerts

**Planned; NotRun.** `src/notification_binding/recipient_reference.rs` is absent from `2187ba166dcc`; see [ALERTS-DESIGN.md](../../ALERTS-DESIGN.md), pinned blob `02334e3964c2c99c5ce6cbbb5dc5309c9a52c7d1`, line 1388.

Reference current allowed recipient; escalation and assignment are not authority bypasses.

Acceptance: IN75-14 (NotRun): Escalation timer and human acknowledgement race, or assigned party loses access. Expected: Use authoritative revision guard, preserve actual outcome and route only to currently eligible audience without granting access.

**File-specific proposed acceptance (NotRun):** Fixture alert occurrence O references recipient slot B, owner result names A only. Refuse mismatch, omit slot details and no send.

Original acceptance trace: `IN75-14`. This is design qualification only; execution and owner acceptance remain NotRun.
