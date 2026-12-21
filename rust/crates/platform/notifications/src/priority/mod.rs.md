# Ownership

This file owns the priority module surface contract for Notifications `priority`. The planned target `src/priority/mod.rs` appears in the [pinned master](../../NOTIFICATIONS-DESIGN.md) at source line 558.

# Does not own

This file does not own domain action, publication approval, financial processing or authorization grants. Only qualified sender/provider evidence can support an external delivery outcome.

# Invariants

Keep one occurrence per original scope and explicit recurrence. Grouping only includes disclosures authorized for this audience; digest, interruption and catch-up do not create additional independent send permission. Expose only declared child interfaces: `delivery_priority.rs`, `fairness_binding.rs`, `priority_definition.rs`, `priority_override.rs`, `priority_policy.rs`, `priority_registry.rs`, `priority_resolution.rs`, `severity_binding.rs`, `starvation_prevention.rs`, `urgency_binding.rs`. Import does not render, publish, transmit or grant access.

Retain source-assigned priority separately from rendered display ordering.

# Integration

```text
authorized owned notices and pinned schedule intents
   ↓
priority module surface
   ↓
qualified digest or schedule handoff
```

Preserve original scoped operation intent and qualified evidence; accepted delivery, durable source mutation, reader observation and downstream application are different.

# Scalability

No semantic limit is imposed on eligible priority module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ScheduleUnknown`, `ScopeMismatch`, `Cancelled`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OccurrenceId`, `SubscriptionRef`, `RecipientRef`, `CandidateIds`, `Zone`, `RuleEdition`, `EffectiveAt`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two notices share priority high but have distinct source IDs and dates; read projection preserves both priorities and identifiers.

Apply [P](../../NOTIFICATIONS-ACCEPTANCE-156.md#p) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
