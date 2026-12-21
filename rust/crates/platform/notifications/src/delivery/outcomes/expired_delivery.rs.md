# Ownership

This file owns expired delivery for Notifications.

Exact planned location: [pinned master](../../../NOTIFICATIONS-DESIGN.md) line 1317; design only, not implementation or execution evidence.

# Does not own

This file does not own membership, key distribution, identity verification, alert resolution or a protected financial effect.

# Invariants

Planned module; absent at the pin. NOTIFICATIONS-DESIGN.md line 1317 specifies src/delivery/outcomes/expired_delivery.rs.

Required behavior: End eligibility for new send without erasing independently confirmed external receipt.

Reconciliation rule: Expired delivery status and prior independently observed receipt are separate historical facts and retain their distinct times.

# Integration

```text
authorised invitation or attention producer
   ↓
expired delivery for Notifications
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

Historical named case `IN75-07` (NotRun), verified [catalogue](../../../../books/PROFILE-ACCEPTANCE.md) line 1648.

File-specific proposed acceptance (NotRun): Opaque notice N1 receipt observed before expiry remains recorded after expiry; expiry does not erase receipt.

IN75-07 (NotRun): An invite reaches expiry or is revoked between queue and eventual receipt. Expected: Recheck before send and acceptance; no grant after expiry/revocation. Preserve qualified notice history.


---



### Revision 75: Expired Delivery For Notifications

**Planned; NotRun.** `src/delivery/outcomes/expired_delivery.rs` is absent from `2187ba166dcc`; see [NOTIFICATIONS-DESIGN.md](../../../NOTIFICATIONS-DESIGN.md), pinned blob `b0a1385ab7061f955e4c91fdcafaa000cda3c3d8`, line 1317.

End eligibility for new send without erasing independently confirmed external receipt.

Acceptance: IN75-07 (NotRun): An invite reaches expiry or is revoked between queue and eventual receipt. Expected: Recheck before send and acceptance; no grant after expiry/revocation. Preserve qualified notice history.
