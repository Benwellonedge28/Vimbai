<!-- Connectivity Deferral evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the connectivity deferral contract for Notifications `scheduling/deferred`. The pinned owner design declares `src/scheduling/deferred/connectivity_deferral.rs` at line 1382.

# Does not own

This file does not own domain action, publication approval, financial processing or authorization grants. Only qualified sender/provider evidence can support an external delivery outcome.

# Invariants

Keep one occurrence per original scope and explicit recurrence. Grouping only includes disclosures authorized for this audience; digest, interruption and catch-up do not create additional independent send permission. For connectivity deferral, inspect original identity and durable owner record before acting; uncertain status must not create another send or change issued history.

# Integration

~~~text
authorized owned notices and pinned schedule intents
   ↓
Connectivity Deferral evidence boundary
   ↓
qualified digest or schedule handoff
~~~

# Scalability

No semantic limit is imposed on eligible connectivity deferral work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ScheduleUnknown`, `ScopeMismatch`, `Cancelled`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OccurrenceId`, `SubscriptionRef`, `RecipientRef`, `CandidateIds`, `Zone`, `RuleEdition`, `EffectiveAt`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An interruption leaves one scheduled digest pending. Resume original occurrence once and exclude a now-revoked report; duplicate trigger does not create a second send. Proposed file-specific synthetic fixture: Preserve original scheduled occurrence through unavailable and recovered mock connectivity; ability to connect does not prove dispatch.
