# Ownership

This file owns cooldown evaluation for Alerts.

Exact repository placement verified against pinned master line 975; planned design only, not implementation evidence.

# Does not own

This file does not own source-domain correction, channel receipt, membership, financial posting or event transport.

# Invariants

Planned module; absent at the pin. ALERTS-DESIGN.md line 975 specifies src/cooldown/cooldown_evaluation.rs.

Required behavior: Check qualified time and policy; duplicate retry cannot extend cooldown silently.

Reconciliation rule: A cooldown report preserves last observed condition and qualified interval coverage, not action outcome.

# Integration

```text
qualified event, observation or authorised monitoring rule
   ↓
cooldown evaluation for Alerts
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

File-specific proposed acceptance (NotRun): A count report has two incomplete periods and no final observation; don't claim cooldown completed.

IN75-13 (NotRun): A condition flaps around activation threshold and has not crossed qualified clearance threshold consistently. Expected: One continuing case with scoped history; correct configured hysteresis and no synthetic remediation.


---



### Revision 75: Cooldown Evaluation For Alerts

**Planned; NotRun.** `src/cooldown/cooldown_evaluation.rs` is absent from `2187ba166dcc`; see [ALERTS-DESIGN.md](../../ALERTS-DESIGN.md), pinned blob `02334e3964c2c99c5ce6cbbb5dc5309c9a52c7d1`, line 975.

Check qualified time and policy; duplicate retry cannot extend cooldown silently.

Acceptance: IN75-13 (NotRun): A condition flaps around activation threshold and has not crossed qualified clearance threshold consistently. Expected: One continuing case with scoped history; correct configured hysteresis and no synthetic remediation.
