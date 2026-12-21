# Ownership

This file owns the notification group contract for Notifications `grouping`. The planned target `src/grouping/notification_group.rs` appears in the [pinned master](../../NOTIFICATIONS-DESIGN.md) at pinned source line 1653.

# Does not own

This file does not own domain action, publication approval, financial processing or authorization grants. Only qualified sender/provider evidence can support an external delivery outcome.

# Invariants

Keep one occurrence per original scope and explicit recurrence. Grouping only includes disclosures authorized for this audience; digest, interruption and catch-up do not create additional independent send permission. Carry notification group with the exact qualified grouping record. Do not infer another scope, source revision or owner outcome.

Grouping may change display count but cannot merge independent read states or delivery evidence.

# Integration

```text
authorized owned notices and pinned schedule intents
   ↓
notification group
   ↓
qualified digest or schedule handoff
```

Preserve original scoped operation intent and qualified evidence; accepted delivery, durable source mutation, reader observation and downstream application are different.

# Scalability

No semantic limit is imposed on eligible notification group work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ScheduleUnknown`, `ScopeMismatch`, `Cancelled`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OccurrenceId`, `SubscriptionRef`, `RecipientRef`, `CandidateIds`, `Zone`, `RuleEdition`, `EffectiveAt`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Group two invoice notices, read one and check group count one unread plus independently unknown external delivery.

Original acceptance context: Apply [P](../../NOTIFICATIONS-ACCEPTANCE-156.md#p) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
