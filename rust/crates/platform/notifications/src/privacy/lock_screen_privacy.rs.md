# Ownership

This file owns lock screen privacy for Notifications.

Exact owning design pin: [rust/crates/platform/notifications/NOTIFICATIONS-DESIGN.md:2152](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/notifications/NOTIFICATIONS-DESIGN.md#L2152).

# Does not own

This file does not own membership, key distribution, identity verification, alert resolution or a protected financial effect.

# Invariants

Planned module; absent at the pin. NOTIFICATIONS-DESIGN.md line 2152 specifies src/privacy/lock_screen_privacy.rs.

Required behavior: Use minimal generic preview and opaque authenticated fetch reference. No disclosure of company/book identity if protected.

**File-specific invariant:** A lock-screen notice must omit protected fields when no exact presentation-context qualification exists, preserving only explicitly approved neutral content.

# Integration

```text
authorised invitation or attention producer
   ↓
lock screen privacy for Notifications
   ↓
authorised recipient or staged delivery service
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

IN75-03 (NotRun): A preview or device lock screen shows invitation or financial notification. Expected: Use minimal authorized display and opaque reference only; no raw link secret, recipient list, private balance or Book content.


---



### Revision 75: Lock Screen Privacy For Notifications

**Planned; NotRun.** `src/privacy/lock_screen_privacy.rs` is absent from `2187ba166dcc`; see [NOTIFICATIONS-DESIGN.md](../../NOTIFICATIONS-DESIGN.md), pinned blob `b0a1385ab7061f955e4c91fdcafaa000cda3c3d8`, line 2152.

Use minimal generic preview and opaque authenticated fetch reference. No disclosure of company/book identity if protected.

Acceptance: IN75-03 (NotRun): A preview or device lock screen shows invitation or financial notification. Expected: Use minimal authorized display and opaque reference only; no raw link secret, recipient list, private balance or Book content.

**File-specific proposed acceptance (NotRun):** Mock notice with public_label/private_note; lock-screen qualification lists public_label only. Return public_label and omit private_note.

Original acceptance trace: `IN75-03`. This is design qualification only; execution and owner acceptance remain NotRun.
