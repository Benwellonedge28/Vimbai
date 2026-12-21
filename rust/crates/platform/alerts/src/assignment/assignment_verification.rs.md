# Ownership

This file owns assignment verification for Alerts.

Exact repository placement verified against pinned master line 1145; planned design only, not implementation evidence.

# Does not own

This file does not own source-domain correction, channel receipt, membership, financial posting or event transport.

# Invariants

Planned module; absent at the pin. ALERTS-DESIGN.md line 1145 specifies src/assignment/assignment_verification.rs.

Required behavior: Check authorised assignment and actual recipient eligibility independently from delivered acknowledgment.

Reconciliation rule: An assignment receipt must identify the alert and revision; a matching assignee alone is not verification.

# Integration

```text
qualified event, observation or authorised monitoring rule
   ↓
assignment verification for Alerts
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

File-specific proposed acceptance (NotRun): Two alerts have the same assignee reference, and a receipt names only A. B remains unverified.

IN75-14 (NotRun): Escalation timer and human acknowledgement race, or assigned party loses access. Expected: Use authoritative revision guard, preserve actual outcome and route only to currently eligible audience without granting access.


---



### Revision 75: Assignment Verification For Alerts

**Planned; NotRun.** `src/assignment/assignment_verification.rs` is absent from `2187ba166dcc`; see [ALERTS-DESIGN.md](../../ALERTS-DESIGN.md), pinned blob `02334e3964c2c99c5ce6cbbb5dc5309c9a52c7d1`, line 1145.

Check authorised assignment and actual recipient eligibility independently from delivered acknowledgment.

Acceptance: IN75-14 (NotRun): Escalation timer and human acknowledgement race, or assigned party loses access. Expected: Use authoritative revision guard, preserve actual outcome and route only to currently eligible audience without granting access.
