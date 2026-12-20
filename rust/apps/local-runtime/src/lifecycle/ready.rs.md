<!-- Ready scoped contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the ready contract for Local Runtime `lifecycle`. The pinned owner design declares `src/lifecycle/ready.rs` at line 938.

# Does not own

This file does not own Book authority, domain effects, Accounting recognition, posting, cryptographic primitives or arbitrary remote execution.

# Invariants

Node start, ready dependencies and current writer authority are separate. First run cannot silently initialize over an existing Book or assume a full runtime profile. For ready, carry lifecycle data with immutable identity, effective scope and version. Evidence from each owner advances only its own outcome.

# Integration

~~~text
approved profile configuration and local runtime context
   ↓
Ready scoped contract
   ↓
scoped ready state and API composition
~~~

# Scalability

No semantic limit is imposed on eligible ready work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ProfileUnsupported`, `StoreUnavailable`, `AuthorityUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `instance_id`, `profile_edition`, `activated_store_id`, `capability_ref`, `readiness_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A restored directory opens without a ready owner store. Runtime reports staged or unavailable, and does not replace it with an empty Book. File-specific observation to verify: Node start, ready dependencies and current writer authority are separate. Watch the retained prior cut and prove no newly qualified owner outcome from missing evidence.
