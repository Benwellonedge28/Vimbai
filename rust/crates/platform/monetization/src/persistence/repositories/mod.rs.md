<!-- Src Persistence Repositories interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `agreements.rs`, `catalogues.rs`, `invoices.rs`, `profiles.rs`, `resources.rs`, `trials.rs`, `usage.rs`. The pinned owner design declares `src/persistence/repositories/mod.rs` at line 1859.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Resume with original operation; mixed partial writes cannot appear activated. Offline cache must preserve authorized local access without extending expired premium entitlement. Expose the mapped local interfaces: `agreements.rs`, `catalogues.rs`, `entitlements.rs`, `invoices.rs`, `payments.rs`, `profiles.rs`, `resources.rs`, `subscriptions.rs`, `trials.rs`, `usage.rs`. Importing has no payment, authority, activation or execution side effects. Verify the declared composition of these previously qualified child contracts: `agreements.rs`, `catalogues.rs`, `invoices.rs`, `profiles.rs`, `resources.rs`, `trials.rs`, `usage.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
durable original merchant intent and scoped entitlement state
   ↓
Src Persistence Repositories interface composition
   ↓
recovery and portability owners
~~~

# Scalability

No semantic limit is imposed on eligible persistence / repositories module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CommitUnknown`, `StaleWriter`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `original_operation_id`, `writer_epoch`, `plan_edition`, `checkpoint`, `materialization_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Lose the response after a verified subscription commit. Retrieve the original result on retry; do not request a second charge or create a second active subscription. For this module, compare closure over `agreements.rs`, `catalogues.rs`, `invoices.rs`, `profiles.rs`, `resources.rs`, `trials.rs`, `usage.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
