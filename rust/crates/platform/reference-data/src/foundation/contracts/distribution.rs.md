<!-- Foundation / distribution; planned design only, no implementation claimed. -->

# Ownership

This file owns the distribution contract for Reference Data `foundation/contracts`. The planned target `src/foundation/contracts/distribution.rs` appears in the [pinned master](../../../REFERENCE-DATA-DESIGN.md) at source line 485.

# Does not own

This file does not own Common numerical or calendar semantics, statutory legal interpretations, accounting standards decisions, market observations, Book permissions or cache storage. No protected or external action runs here.

# Invariants

Dataset references never replace the owner's semantics. Scope identity independently from display aliases; unknown/unsupported code remains explicit. For distribution, link the foundation / contracts record to its original source edition, scope and cutoff. Incomplete evidence may not become a qualified read or published edition. Only an edition qualified for the requested owner, scope and cutoff can be used; an alias, staged package or display label cannot replace it.

# Integration

~~~text
authorized semantic owner and candidate data-package metadata
   ↓
Foundation / distribution
   ↓
typed dataset registry
~~~

# Scalability

No semantic limit is imposed on eligible distribution work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnknownCode`, `OwnerMismatch`, `SchemaUnsupported`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `dataset_id`, `semantic_owner`, `schema_edition`, `record_id`, `effective_interval`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Exercise only this named module boundary as a synthetic fixture; verify for distribution, link the foundation / contracts record to its original source edition, scope and cutoff. Supply a competing observation with identical presentation but conflicting provenance; prior authority remains unchanged and no protected effect is inferred.
