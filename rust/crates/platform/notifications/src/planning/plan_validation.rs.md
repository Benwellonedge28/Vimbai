# Ownership

This file owns plan validation for Notifications.

Exact planned location: [pinned master](../../NOTIFICATIONS-DESIGN.md) line 1252; design only, not implementation or execution evidence.

# Does not own

This file does not own membership, key distribution, identity verification, alert resolution or a protected financial effect.

# Invariants

Planned module; absent at the pin. NOTIFICATIONS-DESIGN.md line 1252 specifies src/planning/plan_validation.rs.

Required behavior: Check request still valid, authorized and current at commit; a delayed plan cannot bypass current scope or expiry.

Reconciliation rule: An inert plan review record distinguishes validation observation from delivery evidence.

# Integration

```text
authorised invitation or attention producer
   ↓
plan validation for Notifications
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

Historical named case `IN75-07` (NotRun), verified [catalogue](../../../books/PROFILE-ACCEPTANCE.md) line 1648.

File-specific proposed acceptance (NotRun): Plan P1 valid but no receipt; show validated plan without claiming notice delivered.

IN75-07 (NotRun): An invite reaches expiry or is revoked between queue and eventual receipt. Expected: Recheck before send and acceptance; no grant after expiry/revocation. Preserve qualified notice history.


---



### Revision 75: Plan Validation For Notifications

**Planned; NotRun.** `src/planning/plan_validation.rs` is absent from `2187ba166dcc`; see [NOTIFICATIONS-DESIGN.md](../../NOTIFICATIONS-DESIGN.md), pinned blob `b0a1385ab7061f955e4c91fdcafaa000cda3c3d8`, line 1252.

Check request still valid, authorized and current at commit; a delayed plan cannot bypass current scope or expiry.

Acceptance: IN75-07 (NotRun): An invite reaches expiry or is revoked between queue and eventual receipt. Expected: Recheck before send and acceptance; no grant after expiry/revocation. Preserve qualified notice history.
