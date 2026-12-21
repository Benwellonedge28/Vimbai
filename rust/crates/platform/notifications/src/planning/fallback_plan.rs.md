# Ownership

This file owns fallback plan for Notifications.

Exact repository placement verified against pinned master line 1249; planned design only, not implementation evidence.

# Does not own

This file does not own membership, key distribution, identity verification, alert resolution or a protected financial effect.

# Invariants

Planned module; absent at the pin. NOTIFICATIONS-DESIGN.md line 1249 specifies src/planning/fallback_plan.rs.

Required behavior: Allow separately qualified fallback only if prior send state is safe, recipient permits and content classification supported.

Reconciliation rule: Fallback plan retains primary occurrence reference, proposed alternate route label and no executed action.

# Integration

```text
authorised invitation or attention producer
   ↓
fallback plan for Notifications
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

File-specific proposed acceptance (NotRun): A synthetic primary attempt has unknown outcome and an alternate plan; no second attempt receipt is fabricated.

IN75-06 (NotRun): Provider call times out after a possible send and fallback channel has lower confidentiality. Expected: Keep outcome unknown and reconcile the same attempt. Do not fallback until independently authorized and safe to avoid duplicates.


---



### Revision 75: Fallback Plan For Notifications

**Planned; NotRun.** `src/planning/fallback_plan.rs` is absent from `2187ba166dcc`; see [NOTIFICATIONS-DESIGN.md](../../NOTIFICATIONS-DESIGN.md), pinned blob `b0a1385ab7061f955e4c91fdcafaa000cda3c3d8`, line 1249.

Allow separately qualified fallback only if prior send state is safe, recipient permits and content classification supported.

Acceptance: IN75-06 (NotRun): Provider call times out after a possible send and fallback channel has lower confidentiality. Expected: Keep outcome unknown and reconcile the same attempt. Do not fallback until independently authorized and safe to avoid duplicates.
