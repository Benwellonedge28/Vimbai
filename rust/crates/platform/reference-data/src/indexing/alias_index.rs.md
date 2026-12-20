<!-- Indexing / alias index; planned design only, no implementation claimed. -->

# Ownership

This file owns the alias index contract for Reference Data `indexing`. The planned target `src/indexing/alias_index.rs` appears in the [pinned master](../../REFERENCE-DATA-DESIGN.md) at source line 1803.

# Does not own

This file does not own Common numerical or calendar semantics, statutory legal interpretations, accounting standards decisions, market observations, Book permissions or cache storage. No protected action is initiated here.

# Invariants

Preserve raw values/units and explicit mapping status. Mapped syntax is not verified authority; collisions and missing required provenance block qualification. For alias index, preserve raw source reference and declared units or code namespace. Distinguish unknown, ambiguous, unsupported and confirmed unmapped instead of choosing a default. Staged data is not active evidence. Aliases do not replace owner identity or authoritative semantics.

# Integration

~~~text
approved source and original versioned package
   ↓
Indexing / alias index
   ↓
staged normalized candidates and review
~~~

# Scalability

No semantic limit is imposed on eligible alias index work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MappingAmbiguous`, `InputMalformed`, `ProvenanceMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_id`, `source_record_id`, `evidence_ref`, `mapping_edition`, `quality_state`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Use positive and violating scoped fixtures for this rule: For alias index, preserve raw source reference and declared units or code namespace. Keep the count and labels equal but swap one owning identity or version; the candidate fails cutover and the original remains readable.
