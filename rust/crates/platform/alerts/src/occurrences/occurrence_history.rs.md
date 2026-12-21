# Ownership

This file owns occurrence history for Alerts.

Exact planned location: [pinned master](../../ALERTS-DESIGN.md) line 908; design only, not implementation or execution evidence.

# Does not own

This file does not own source-domain correction, channel receipt, membership, financial posting or event transport.

# Invariants

Planned module; absent at the pin. ALERTS-DESIGN.md line 908 specifies src/occurrences/occurrence_history.rs.

Required behavior: Maintain stable occurrence-to-alert links and revisions across migration and reconstruction.

Reconciliation rule: Historical occurrence lineage preserves original occurrence-to-alert mapping and exact revision through reconstruction.

# Integration

```text
qualified event, observation or authorised monitoring rule
   ↓
occurrence history for Alerts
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

File-specific proposed acceptance (NotRun): Old two records map A→O1 and B→O2; replacement swaps them; classify mismatch even though counts agree.

IN75-15 (NotRun): An invite or alert migration keeps counts but swaps owner, recipient, privacy scope or original operation links. Expected: Block activation on exact linkage discrepancy and retain prior readable state.


---



### Revision 75: Occurrence History For Alerts

**Planned; NotRun.** `src/occurrences/occurrence_history.rs` is absent from `2187ba166dcc`; see [ALERTS-DESIGN.md](../../ALERTS-DESIGN.md), pinned blob `02334e3964c2c99c5ce6cbbb5dc5309c9a52c7d1`, line 908.

Maintain stable occurrence-to-alert links and revisions across migration and reconstruction.

Acceptance: IN75-15 (NotRun): An invite or alert migration keeps counts but swaps owner, recipient, privacy scope or original operation links. Expected: Block activation on exact linkage discrepancy and retain prior readable state.
