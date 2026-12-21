<!-- Src Resolution interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `aggregation.rs`, `decision.rs`, `decision_reason.rs`, `evaluation/mod.rs`, `explanation/mod.rs`, `request.rs`, `resolution_trace.rs`, `snapshot.rs`. The pinned owner design declares `src/resolution/mod.rs` at line 1052.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Accept only registered internal typed capabilities, never arbitrary executable content. Capability request or message receipt is not independent domain completion. Expose the mapped local interfaces: `aggregation.rs`, `decision.rs`, `decision_reason.rs`, `evaluation/`, `explanation/`, `precedence.rs`, `request.rs`, `resolution_trace.rs`, `resolver.rs`, `snapshot.rs`. Importing has no payment, authority, activation or execution side effects. Verify the declared composition of these previously qualified child contracts: `aggregation.rs`, `decision.rs`, `decision_reason.rs`, `evaluation/mod.rs`, `explanation/mod.rs`, `request.rs`, `resolution_trace.rs`, `snapshot.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved registered business capability and typed request
   ↓
Src Resolution interface composition
   ↓
authorized independent domain owner
~~~

# Scalability

No semantic limit is imposed on eligible resolution module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CapabilityUnqualified`, `InputInvalid`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `capability_id`, `operation_id`, `input_contract`, `scope_id`, `effect_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A registered internal task accepts a request then loses its reply; resolve original operation using owner evidence, not success by transport or repeat effect. For this module, compare closure over `aggregation.rs`, `decision.rs`, `decision_reason.rs`, `evaluation/mod.rs`, `explanation/mod.rs`, `request.rs`, `resolution_trace.rs`, `snapshot.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
