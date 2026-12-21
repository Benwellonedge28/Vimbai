# Ownership

This file owns the delivery priority contract for Notifications `priority`. The planned target `src/priority/delivery_priority.rs` appears in the [pinned master](../../NOTIFICATIONS-DESIGN.md) at pinned source line 565.

# Does not own

This file does not own domain action, publication approval, financial processing or authorization grants. Only qualified sender/provider evidence can support an external delivery outcome.

# Invariants

Keep one occurrence per original scope and explicit recurrence. Grouping only includes disclosures authorized for this audience; digest, interruption and catch-up do not create additional independent send permission. Keep delivery priority pinned to authorized edition, recipient scope and original operation. Record ordered attempts without deriving accepted delivery from addressing, dispatch or a generic receipt.

Priority is a presentation/admission hint, not proof of owner commitment or an override of current preferences.

# Integration

```text
authorized owned notices and pinned schedule intents
   ↓
delivery priority
   ↓
qualified digest or schedule handoff
```

Preserve original scoped operation intent and qualified evidence; accepted delivery, durable source mutation, reader observation and downstream application are different.

# Scalability

No semantic limit is imposed on eligible delivery priority work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ScheduleUnknown`, `ScopeMismatch`, `Cancelled`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OccurrenceId`, `SubscriptionRef`, `RecipientRef`, `CandidateIds`, `Zone`, `RuleEdition`, `EffectiveAt`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Set record urgent with quiet hours active; urgent label visible in fixture, while eligibility remains deferred.

Original acceptance context: Apply [P](../../NOTIFICATIONS-ACCEPTANCE-156.md#p) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
