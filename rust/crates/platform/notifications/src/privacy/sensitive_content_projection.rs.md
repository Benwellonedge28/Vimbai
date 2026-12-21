# Ownership

This file owns sensitive content projection for Notifications.

Exact owning design pin: [rust/crates/platform/notifications/NOTIFICATIONS-DESIGN.md:2153](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/notifications/NOTIFICATIONS-DESIGN.md#L2153).

# Does not own

This file does not own membership, key distribution, identity verification, alert resolution or a protected financial effect.

# Invariants

Planned module; absent at the pin. NOTIFICATIONS-DESIGN.md line 2153 specifies src/privacy/sensitive_content_projection.rs.

Required behavior: Use current authorized source context and mask protected financial or key material from preview/export.

**File-specific invariant:** Sensitive projection includes only named fields qualified by independent current owner result. Unlisted fields and their existence indicators are omitted.

# Integration

```text
authorised invitation or attention producer
   ↓
sensitive content projection for Notifications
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



### Revision 75: Sensitive Content Projection For Notifications

**Planned; NotRun.** `src/privacy/sensitive_content_projection.rs` is absent from `2187ba166dcc`; see [NOTIFICATIONS-DESIGN.md](../../NOTIFICATIONS-DESIGN.md), pinned blob `b0a1385ab7061f955e4c91fdcafaa000cda3c3d8`, line 2153.

Use current authorized source context and mask protected financial or key material from preview/export.

Acceptance: IN75-03 (NotRun): A preview or device lock screen shows invitation or financial notification. Expected: Use minimal authorized display and opaque reference only; no raw link secret, recipient list, private balance or Book content.

**File-specific proposed acceptance (NotRun):** Toy descriptor has three fields and qualification lists one. Return only named field, no hidden-field count or value, no send.

Original acceptance trace: `IN75-03`. This is design qualification only; execution and owner acceptance remain NotRun.
