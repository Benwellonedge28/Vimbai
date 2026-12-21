<!-- Foundation / policies; planned design only, no implementation claimed. -->

# Ownership

This file owns the policies contract for Reference Data `foundation`. The planned target `src/foundation/policies.rs` appears in the [pinned master](../../REFERENCE-DATA-DESIGN.md) at source line 471.

# Does not own

This file does not own Common numerical or calendar semantics, statutory legal interpretations, accounting standards decisions, market observations, Book permissions or cache storage. No protected effect is executed here.

# Invariants

Dataset references never replace the owner's semantics. Scope identity independently from display aliases; unknown/unsupported code remains explicit. For policies, link the foundation record to its original source edition, scope and cutoff. Incomplete evidence may not become a qualified read or published edition. A staged or aliased record is not an active owner edition; preserve scope, provenance and effective interval.

# Integration

~~~text
authorized semantic owner and candidate data-package metadata
   ↓
Foundation / policies
   ↓
typed dataset registry
~~~

# Scalability

No semantic limit is imposed on eligible policies work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnknownCode`, `OwnerMismatch`, `SchemaUnsupported`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `dataset_id`, `semantic_owner`, `schema_edition`, `record_id`, `effective_interval`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/foundation/policies.rs, use an isolated fixture for this contract: For policies, link the foundation record to its original source edition, scope and cutoff. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.
