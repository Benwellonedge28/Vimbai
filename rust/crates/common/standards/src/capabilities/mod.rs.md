## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

What Vimbai can show it supports.

<!-- Src Capabilities interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `capability.rs`, `capability_composition.rs`, `capability_manifest.rs`, `capability_resolution.rs`, `component_reference.rs`, `component_version.rs`, `coverage_report.rs`, `implementation_limitation.rs`, `implementation_status.rs`, `requirement_support.rs`, `supported_scope.rs`, `unsupported_scope.rs`, `verification_evidence.rs`, `verification_status.rs`. The pinned owner design declares `src/capabilities/mod.rs` at line 642.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

A reference identifies a publication and edition; name similarity or catalogue presence is not authority or adoption. Keep absent and ambiguous IDs distinct. Expose only the applicable mapped interfaces: `capability.rs`, `capability_composition.rs`, `capability_manifest.rs`, `capability_resolution.rs`, `component_reference.rs`, `component_version.rs`, `coverage_report.rs`, `implementation_limitation.rs`, `implementation_status.rs`, `requirement_support.rs`, `supported_scope.rs`, `unsupported_scope.rs`, `verification_evidence.rs`, `verification_status.rs`. Importing a module does not adopt a rule or change canonical records. Verify the declared composition of these previously qualified child contracts: `capability.rs`, `capability_composition.rs`, `capability_manifest.rs`, `capability_resolution.rs`, `component_reference.rs`, `component_version.rs`, `coverage_report.rs`, `implementation_limitation.rs`, `implementation_status.rs`, `requirement_support.rs`, `supported_scope.rs`, `unsupported_scope.rs`, `verification_evidence.rs`, `verification_status.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
verified publisher identity and controlled catalogue records
   ↓
Src Capabilities interface composition
   ↓
standards catalogue and common consumers
~~~

# Scalability

No semantic limit is imposed on eligible capabilities module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AuthorityUnverified`, `UnknownEdition`, `AmbiguousReference`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `authority_ref`, `standard_id`, `edition_ref`, `semantic_owner`, `reference_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Two different publishers use the same title. Queries without an authority return ambiguity rather than selecting the first result. For this module, compare closure over `capability.rs`, `capability_composition.rs`, `capability_manifest.rs`, `capability_resolution.rs`, `component_reference.rs`, `component_version.rs`, `coverage_report.rs`, `implementation_limitation.rs`, `implementation_status.rs`, `requirement_support.rs`, `supported_scope.rs`, `unsupported_scope.rs`, `verification_evidence.rs`, `verification_status.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
