<!-- Reference-Data supporting evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the supporting evidence contract for Reference Data `providers/manual`. The planned target `src/providers/manual/supporting_evidence.rs` appears in the pinned master at source line 761.

# Does not own

This file does not own Common numerical or calendar semantics, statutory legal interpretations, accounting standards decisions, market observations, Book permissions or cache storage; no action dispatch, authority change, live mutation or financial effect.

# Invariants

Preserve raw values/units and explicit mapping status. Mapped syntax is not verified authority; collisions and missing required provenance block qualification. For supporting evidence, preserve precise evidence ownership and scope, and sanitize observations. Validation of metadata or a derived hit cannot substitute for a complete owner result.

# Integration

~~~text
approved source and original versioned package
   ↓
Reference-Data supporting evidence
   ↓
staged normalized candidates and review
~~~

# Scalability

No semantic limit is imposed on eligible supporting evidence work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MappingAmbiguous`, `InputMalformed`, `ProvenanceMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_id`, `source_record_id`, `evidence_ref`, `mapping_edition`, `quality_state`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Two source codes with equal names refer to different jurisdictions. Keep stable distinct IDs and flag ambiguous lookup instead of conflating them. Separately verify this supporting evidence read model reports unavailable rather than making an unqualified owner result appear complete.
