# Ownership

This file owns reassignment for Alerts.

Exact repository placement verified against pinned master line 1141; planned design only, not implementation evidence.

# Does not own

This file does not own source-domain correction, channel receipt, membership, financial posting or event transport.

# Invariants

Planned module; absent at the pin. ALERTS-DESIGN.md line 1141 specifies src/assignment/reassignment.rs.

Required behavior: Require current role eligibility and compare prior version before replacing destination.

Reconciliation rule: A reassignment descriptor retains predecessor assignment and distinct proposed successor; no implicit acknowledgment transfer.

# Integration

```text
qualified event, observation or authorised monitoring rule
   ↓
reassignment for Alerts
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

File-specific proposed acceptance (NotRun): Assignment revision 3 is accepted; revision 4 changes responsible reference. Revision 4 is not accepted by revision 3 evidence.

IN75-14 (NotRun): Escalation timer and human acknowledgement race, or assigned party loses access. Expected: Use authoritative revision guard, preserve actual outcome and route only to currently eligible audience without granting access.


---



### Revision 75: Reassignment For Alerts

**Planned; NotRun.** `src/assignment/reassignment.rs` is absent from `2187ba166dcc`; see [ALERTS-DESIGN.md](../../ALERTS-DESIGN.md), pinned blob `02334e3964c2c99c5ce6cbbb5dc5309c9a52c7d1`, line 1141.

Require current role eligibility and compare prior version before replacing destination.

Acceptance: IN75-14 (NotRun): Escalation timer and human acknowledgement race, or assigned party loses access. Expected: Use authoritative revision guard, preserve actual outcome and route only to currently eligible audience without granting access.
