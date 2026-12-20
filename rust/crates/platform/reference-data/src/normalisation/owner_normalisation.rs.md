<!-- Normalisation / owner normalisation; planned design only, no implementation claimed. -->

# Ownership

This file owns the owner normalisation contract for Reference Data `normalisation`. The planned target `src/normalisation/owner_normalisation.rs` appears in the [pinned master](../../REFERENCE-DATA-DESIGN.md) at source line 904.

# Does not own

This file does not own Common numerical or calendar semantics, statutory legal interpretations, accounting standards decisions, market observations, Book permissions or cache storage. No protected or external action runs here.

# Invariants

Preserve raw values/units and explicit mapping status. Mapped syntax is not verified authority; collisions and missing required provenance block qualification. For owner normalisation, preserve raw source reference and declared units or code namespace. Distinguish unknown, ambiguous, unsupported and confirmed unmapped instead of choosing a default. Only an edition qualified for the requested owner, scope and cutoff can be used; an alias, staged package or display label cannot replace it.

# Integration

~~~text
approved source and original versioned package
   ↓
Normalisation / owner normalisation
   ↓
staged normalized candidates and review
~~~

# Scalability

No semantic limit is imposed on eligible owner normalisation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MappingAmbiguous`, `InputMalformed`, `ProvenanceMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_id`, `source_record_id`, `evidence_ref`, `mapping_edition`, `quality_state`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Exercise only this named module boundary as a synthetic fixture; verify for owner normalisation, preserve raw source reference and declared units or code namespace. Supply a competing observation with identical presentation but conflicting provenance; prior authority remains unchanged and no protected effect is inferred.
