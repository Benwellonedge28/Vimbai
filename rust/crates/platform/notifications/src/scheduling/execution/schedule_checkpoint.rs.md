<!-- Schedule Checkpoint; planned design only, no implementation claimed. -->

# Ownership

This file owns the schedule checkpoint contract for Notifications `scheduling/execution`. The pinned owner design declares `src/scheduling/execution/schedule_checkpoint.rs` at line 1394.

# Does not own

This file does not own domain action, publication approval, financial processing or authorization grants. Only qualified sender/provider evidence can support an external delivery outcome.

# Invariants

Keep one occurrence per original scope and explicit recurrence. Grouping only includes disclosures authorized for this audience; digest, interruption and catch-up do not create additional independent send permission. Keep schedule checkpoint pinned to authorized edition, recipient scope and original operation. Record ordered attempts without deriving accepted delivery from addressing, dispatch or a generic receipt.

# Integration

~~~text
authorized owned notices and pinned schedule intents
   ↓
Schedule Checkpoint
   ↓
qualified digest or schedule handoff
~~~

# Scalability

No semantic limit is imposed on eligible schedule checkpoint work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ScheduleUnknown`, `ScopeMismatch`, `Cancelled`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OccurrenceId`, `SubscriptionRef`, `RecipientRef`, `CandidateIds`, `Zone`, `RuleEdition`, `EffectiveAt`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An interruption leaves one scheduled digest pending. Resume original occurrence once and exclude a now-revoked report; duplicate trigger does not create a second send. At the schedule checkpoint boundary, verify that keep schedule checkpoint pinned to authorized edition, recipient scope and original operation. Record unfinished coverage separately.
