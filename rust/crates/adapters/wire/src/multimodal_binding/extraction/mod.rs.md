<!-- Src Multimodal Binding Extraction interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `bounding_region_binding.rs`, `confidence_binding.rs`, `extracted_field_binding.rs`, `extracted_table_binding.rs`, `extraction_result_binding.rs`, `source_evidence_binding.rs`. The pinned owner design declares `src/multimodal_binding/extraction/mod.rs` at line 2034.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Candidate data never becomes an approved document or posted entry by serialization. Use approved library binding and explicit projection; no exposure of unauthorized contents or metadata. Expose only the mapped local interfaces: `bounding_region_binding.rs`, `confidence_binding.rs`, `extracted_field_binding.rs`, `extracted_table_binding.rs`, `extraction_result_binding.rs`, `source_evidence_binding.rs`. Importing starts neither processing nor financial effects. Verify the declared composition of these previously qualified child contracts: `bounding_region_binding.rs`, `confidence_binding.rs`, `extracted_field_binding.rs`, `extracted_table_binding.rs`, `extraction_result_binding.rs`, `source_evidence_binding.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified extraction references, presentation rules and destination policy
   ↓
Src Multimodal Binding Extraction interface composition
   ↓
authorized Review and reporting readers
~~~

# Scalability

No semantic limit is imposed on eligible multimodal binding / extraction module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AccessDenied`, `SourceStale`, `UnqualifiedExtraction`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_revision`, `extraction_revision`, `projection_ref`, `access_revision`, `evidence_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Export a redacted receipt to an authorized reader, excluding private hidden fields. Correcting the original invalidates any approval bound to the prior extraction edition. For this module, compare closure over `bounding_region_binding.rs`, `confidence_binding.rs`, `extracted_field_binding.rs`, `extracted_table_binding.rs`, `extraction_result_binding.rs`, `source_evidence_binding.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
