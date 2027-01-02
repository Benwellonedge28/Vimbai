## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built as files: the checks are in `StandardsRegistry::build` and the constructors.

<!-- Src Validation module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named validation module interfaces, including `adoption.rs`, `amendment.rs`, `applicability.rs`, `authority.rs`, `capability.rs`, `document_structure.rs`, `edition.rs`, `identity.rs`, `mapping.rs`, `profile.rs`, `publication.rs`, `references.rs`, `registry.rs`, `relationships.rs`, `requirement.rs`, `standard.rs`, `temporal.rs`, `validation_report.rs`. The pinned owner design declares `src/validation/mod.rs` at line 868.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Partial mappings are explicitly partial; acceptance evidence must be independently reviewed. A passed syntax check or mapping is not certification. Expose only the applicable mapped interfaces: `adoption.rs`, `amendment.rs`, `applicability.rs`, `authority.rs`, `capability.rs`, `document_structure.rs`, `edition.rs`, `identity.rs`, `mapping.rs`, `profile.rs`, `publication.rs`, `references.rs`, `registry.rs`, `relationships.rs`, `requirement.rs`, `standard.rs`, `temporal.rs`, `validation_report.rs`. Importing a module does not adopt a rule or change canonical records. Expose each previously verified child interface only in its declared role: `adoption.rs`, `amendment.rs`, `applicability.rs`, `authority.rs`, `capability.rs`, `document_structure.rs`, `edition.rs`, `identity.rs`, `mapping.rs`, `profile.rs`, `publication.rs`, `references.rs`, `registry.rs`, `relationships.rs`, `requirement.rs`, `standard.rs`, `temporal.rs`, `validation_report.rs`. Importing the group dispatches no work.

# Integration

~~~text
source editions and approved reference mappings
   ↓
Src Validation module boundary
   ↓
scoped conformance review
~~~

# Scalability

No semantic limit is imposed on eligible validation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MappingPartial`, `RequirementUnverified`, `ConformanceNotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_edition`, `target_edition`, `mapping_kind`, `requirement_ref`, `evidence_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Map 8 of 10 source requirements. Preserve two unresolved items and do not report complete conformance or automatically approve a submission. In a synthetic composition fixture, import each previously qualified child (`adoption.rs`, `amendment.rs`, `applicability.rs`, `authority.rs`, `capability.rs`, `document_structure.rs`, `edition.rs`, `identity.rs`, `mapping.rs`, `profile.rs`, `publication.rs`, `references.rs`, `registry.rs`, `relationships.rs`, `requirement.rs`, `standard.rs`, `temporal.rs`, `validation_report.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
