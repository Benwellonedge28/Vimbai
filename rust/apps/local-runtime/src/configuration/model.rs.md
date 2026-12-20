<!-- Model completeness evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the model contract for Local Runtime `configuration`. The pinned owner design declares `src/configuration/model.rs` at line 541.

# Does not own

This file does not own Book authority, domain effects, Accounting recognition, posting, cryptographic primitives or arbitrary remote execution.

# Invariants

Node start, ready dependencies and current writer authority are separate. First run cannot silently initialize over an existing Book or assume a full runtime profile. For model, carry configuration data with immutable identity, effective scope and version. Evidence from each owner advances only its own outcome.

# Integration

~~~text
approved profile configuration and local runtime context
   ↓
Model completeness evidence
   ↓
scoped ready state and API composition
~~~

# Scalability

No semantic limit is imposed on eligible model work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ProfileUnsupported`, `StoreUnavailable`, `AuthorityUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `instance_id`, `profile_edition`, `activated_store_id`, `capability_ref`, `readiness_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A restored directory opens without a ready owner store. Runtime reports staged or unavailable, and does not replace it with an empty Book. For this typed boundary: Compare a complete local synthetic observation with a second observation missing its required owner basis. Keep the original observed values for `profile_edition`, `capability_ref`, `readiness_kind` distinct from the unqualified observation; do not flatten the difference to one success/default. Use a local synthetic fixture; observe no source writes.
