# Ownership

This file owns assignment acceptance for Alerts.

Exact repository placement verified against pinned master line 1140; planned design only, not implementation evidence.

# Does not own

This file does not own source-domain correction, channel receipt, membership, financial posting or event transport.

# Invariants

Planned module; absent at the pin. ALERTS-DESIGN.md line 1140 specifies src/assignment/assignment_acceptance.rs.

Required behavior: Record explicit owner assumption of responsibility, not implied by mark read.

Reconciliation rule: Record acceptance only against the original assignment revision and explicit owner receipt; no assignment execution.

# Integration

```text
qualified event, observation or authorised monitoring rule
   ↓
assignment acceptance for Alerts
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

File-specific proposed acceptance (NotRun): Synthetic alert A assignment revision 2 receives an acceptance referring to revision 1. Keep revision 2 acceptance unknown.

IN75-10 (NotRun): A notice is read while the related alert occurrence persists or its invite is still unaccepted. Expected: Read, alert acknowledgement, alert closure and membership activation remain independent evidence.


---



### Revision 75: Assignment Acceptance For Alerts

**Planned; NotRun.** `src/assignment/assignment_acceptance.rs` is absent from `2187ba166dcc`; see [ALERTS-DESIGN.md](../../ALERTS-DESIGN.md), pinned blob `02334e3964c2c99c5ce6cbbb5dc5309c9a52c7d1`, line 1140.

Record explicit owner assumption of responsibility, not implied by mark read.

Acceptance: IN75-10 (NotRun): A notice is read while the related alert occurrence persists or its invite is still unaccepted. Expected: Read, alert acknowledgement, alert closure and membership activation remain independent evidence.
