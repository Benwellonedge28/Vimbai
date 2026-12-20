<!-- Foundation / resource limits; planned design only, no implementation claimed. -->

# Ownership

This file owns the resource limits contract for Reference Data `foundation`. The planned target `src/foundation/resource_limits.rs` appears in the [pinned master](../../REFERENCE-DATA-DESIGN.md) at source line 472.

# Does not own

This file does not own Common numerical or calendar semantics, statutory legal interpretations, accounting standards decisions, market observations, Book permissions or cache storage. No protected effect is executed here.

# Invariants

Dataset references never replace the owner's semantics. Scope identity independently from display aliases; unknown/unsupported code remains explicit. For resource limits, isolate scope and workload, and enforce configured resource policy. Surface incomplete outcomes; coalesce only matching authorized requests and do not change owner records. A staged or aliased record is not an active owner edition; preserve scope, provenance and effective interval.

# Integration

~~~text
authorized semantic owner and candidate data-package metadata
   ↓
Foundation / resource limits
   ↓
typed dataset registry
~~~

# Scalability

No semantic limit is imposed on eligible resource limits work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnknownCode`, `OwnerMismatch`, `SchemaUnsupported`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `dataset_id`, `semantic_owner`, `schema_edition`, `record_id`, `effective_interval`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/foundation/resource_limits.rs, use an isolated fixture for this contract: For resource limits, isolate scope and workload, and enforce configured resource policy. Keep count and display label equal, swap the single owner ID or edition governed here, and require an explicit incompatibility without coalescing old records.
