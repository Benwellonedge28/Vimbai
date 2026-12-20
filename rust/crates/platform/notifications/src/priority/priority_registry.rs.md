<!-- Priority / priority registry; planned design only, no implementation claimed. -->

# Ownership

This file owns the priority registry contract for Notifications `priority`. The planned target `src/priority/priority_registry.rs` appears in the [pinned master](../../NOTIFICATIONS-DESIGN.md) at source line 560.

# Does not own

This file does not own domain action, publication approval, financial processing or authorization grants. Only qualified sender/provider evidence can support an external delivery outcome. No protected effect is executed here.

# Invariants

Keep one occurrence per original scope and explicit recurrence. Grouping only includes disclosures authorized for this audience; digest, interruption and catch-up do not create additional independent send permission. Carry priority registry with the exact qualified priority record. Do not infer another scope, source revision or owner outcome. This record only describes qualified local inbox or preference history. It does not send, queue, route or resume any message.

# Integration

~~~text
authorized owned notices and pinned schedule intents
   ↓
Priority / priority registry
   ↓
qualified digest or schedule handoff
~~~

# Scalability

No semantic limit is imposed on eligible priority registry work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ScheduleUnknown`, `ScopeMismatch`, `Cancelled`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OccurrenceId`, `SubscriptionRef`, `RecipientRef`, `CandidateIds`, `Zone`, `RuleEdition`, `EffectiveAt`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/priority/priority_registry.rs, use an isolated fixture for this contract: Carry priority registry with the exact qualified priority record. Keep count and display label equal, swap the single owner ID or edition governed here, and require an explicit incompatibility without coalescing old records.
