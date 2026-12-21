# Ownership

This file owns persistent occurrence for Alerts.

Exact repository placement verified against pinned master line 913; planned design only, not implementation evidence.

# Does not own

This file does not own source-domain correction, channel receipt, membership, financial posting or event transport.

# Invariants

Planned module; absent at the pin. ALERTS-DESIGN.md line 913 specifies src/occurrences/persistent_occurrence.rs.

Required behavior: Maintain continuing qualified condition and bounded re-notification policy, without creating new case on each poll.

Reconciliation rule: Persistent occurrence observation retains source interval and original alert subject; gaps never prove continuous observation.

# Integration

```text
qualified event, observation or authorised monitoring rule
   ↓
persistent occurrence for Alerts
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

File-specific proposed acceptance (NotRun): Synthetic record observes condition at minutes 1 and 5 but no intermediate samples; unknown continuity, retain both observations.

IN75-13 (NotRun): A condition flaps around activation threshold and has not crossed qualified clearance threshold consistently. Expected: One continuing case with scoped history; correct configured hysteresis and no synthetic remediation.


---



### Revision 75: Persistent Occurrence For Alerts

**Planned; NotRun.** `src/occurrences/persistent_occurrence.rs` is absent from `2187ba166dcc`; see [ALERTS-DESIGN.md](../../ALERTS-DESIGN.md), pinned blob `02334e3964c2c99c5ce6cbbb5dc5309c9a52c7d1`, line 913.

Maintain continuing qualified condition and bounded re-notification policy, without creating new case on each poll.

Acceptance: IN75-13 (NotRun): A condition flaps around activation threshold and has not crossed qualified clearance threshold consistently. Expected: One continuing case with scoped history; correct configured hysteresis and no synthetic remediation.
