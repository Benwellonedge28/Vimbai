# Ownership

This file owns occurrence identity for Alerts.

Exact planned location: [pinned master](../../ALERTS-DESIGN.md) line 907; design only, not implementation or execution evidence.

# Does not own

This file does not own source-domain correction, channel receipt, membership, financial posting or event transport.

# Invariants

Planned module; absent at the pin. ALERTS-DESIGN.md line 907 specifies src/occurrences/occurrence_identity.rs.

Required behavior: Key by scope, event identity, rule and appropriate recurrence semantics; not raw amount.

Reconciliation rule: Canonical occurrence identity preserves opaque source event and scope association and is not inferred from amounts or label.

# Integration

```text
qualified event, observation or authorised monitoring rule
   ↓
occurrence identity for Alerts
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

Historical named case `IN75-11` (NotRun), verified [catalogue](../../../books/PROFILE-ACCEPTANCE.md) line 1652.

File-specific proposed acceptance (NotRun): Two events have same label but separate original IDs; expect different occurrence identities.

IN75-11 (NotRun): Duplicate evidence represents the same alert observation, followed by a different event of equal amount. Expected: Same canonical event does not create another occurrence; distinct material event is retained without false deduplication.


---



### Revision 75: Occurrence Identity For Alerts

**Planned; NotRun.** `src/occurrences/occurrence_identity.rs` is absent from `2187ba166dcc`; see [ALERTS-DESIGN.md](../../ALERTS-DESIGN.md), pinned blob `02334e3964c2c99c5ce6cbbb5dc5309c9a52c7d1`, line 907.

Key by scope, event identity, rule and appropriate recurrence semantics; not raw amount.

Acceptance: IN75-11 (NotRun): Duplicate evidence represents the same alert observation, followed by a different event of equal amount. Expected: Same canonical event does not create another occurrence; distinct material event is retained without false deduplication.
