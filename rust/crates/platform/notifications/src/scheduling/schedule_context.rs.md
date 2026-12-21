<!-- Scheduling / schedule context; planned design only, no implementation claimed. -->

# Ownership

This file owns the schedule context contract for Notifications `scheduling`. The planned target `src/scheduling/schedule_context.rs` appears in the [pinned master](../../NOTIFICATIONS-DESIGN.md) at source line 1371.

# Does not own

This file does not own domain action, publication approval, financial processing or authorization grants. Only qualified sender/provider evidence can support an external delivery outcome. No protected effect is executed here.

# Invariants

Keep one occurrence per original scope and explicit recurrence. Grouping only includes disclosures authorized for this audience; digest, interruption and catch-up do not create additional independent send permission. Keep schedule context pinned to authorized edition, recipient scope and original operation. Record ordered attempts without deriving accepted delivery from addressing, dispatch or a generic receipt. A local history or preference record is not authorization to queue, route, send, receive, or resume any message.

# Integration

~~~text
authorized owned notices and pinned schedule intents
   ↓
Scheduling / schedule context
   ↓
qualified digest or schedule handoff
~~~

# Scalability

No semantic limit is imposed on eligible schedule context work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ScheduleUnknown`, `ScopeMismatch`, `Cancelled`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OccurrenceId`, `SubscriptionRef`, `RecipientRef`, `CandidateIds`, `Zone`, `RuleEdition`, `EffectiveAt`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/scheduling/schedule_context.rs, use an isolated fixture for this contract: Keep schedule context pinned to authorized edition, recipient scope and original operation. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.
