# Ownership

This file owns occurrence reconciliation for Alerts.

Exact planned location: [pinned master](../../ALERTS-DESIGN.md) line 914; design only, not implementation or execution evidence.

# Does not own

This file does not own source-domain correction, channel receipt, membership, financial posting or event transport.

# Invariants

Planned module; absent at the pin. ALERTS-DESIGN.md line 914 specifies src/occurrences/occurrence_reconciliation.rs.

Required behavior: Match canonical event, alert and scope relations exactly rather than counts.

Reconciliation rule: Reconciliation records exact missing, added and mismatched occurrence links rather than reporting matched count only.

# Integration

```text
qualified event, observation or authorised monitoring rule
   ↓
occurrence reconciliation for Alerts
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

Historical named case `IN75-15` (NotRun), verified [catalogue](../../../books/PROFILE-ACCEPTANCE.md) line 1656.

File-specific proposed acceptance (NotRun): Two equal-count lists map distinct occurrence O2 to wrong alert; report mismatched association.

IN75-15 (NotRun): An invite or alert migration keeps counts but swaps owner, recipient, privacy scope or original operation links. Expected: Block activation on exact linkage discrepancy and retain prior readable state.


---



### Revision 75: Occurrence Reconciliation For Alerts

**Planned; NotRun.** `src/occurrences/occurrence_reconciliation.rs` is absent from `2187ba166dcc`; see [ALERTS-DESIGN.md](../../ALERTS-DESIGN.md), pinned blob `02334e3964c2c99c5ce6cbbb5dc5309c9a52c7d1`, line 914.

Match canonical event, alert and scope relations exactly rather than counts.

Acceptance: IN75-15 (NotRun): An invite or alert migration keeps counts but swaps owner, recipient, privacy scope or original operation links. Expected: Block activation on exact linkage discrepancy and retain prior readable state.
