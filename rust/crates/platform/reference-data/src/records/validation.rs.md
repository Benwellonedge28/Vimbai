<!-- Validation; planned design only, no implementation claimed. -->

# Ownership

This file owns the validation contract for Reference Data `records`. The pinned owner design declares `src/records/validation.rs` at line 616.

# Does not own

This file does not own Common numerical or calendar semantics, statutory legal interpretations, accounting standards decisions, market observations, Book permissions or cache storage.

# Invariants

Dataset references never replace the owner's semantics. Scope identity independently from display aliases; unknown/unsupported code remains explicit. For validation, preserve raw source reference and declared units or code namespace. Distinguish unknown, ambiguous, unsupported and confirmed unmapped instead of choosing a default.

# Integration

~~~text
authorized semantic owner and candidate data-package metadata
   ↓
Validation
   ↓
typed dataset registry
~~~

# Scalability

No semantic limit is imposed on eligible validation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnknownCode`, `OwnerMismatch`, `SchemaUnsupported`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `dataset_id`, `semantic_owner`, `schema_edition`, `record_id`, `effective_interval`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A new unsupported currency string is not assumed to be a known two-decimal currency in a qualified operation. For the validation boundary, assert the named invariant without changing owner state; record missing coverage separately.
