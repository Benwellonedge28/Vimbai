<!-- Src Transformation Validation interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `completeness_validation.rs`, `mapping_validation.rs`, `precision_validation.rs`, `semantic_binding.rs`. The pinned owner design declares `src/transformation/validation/mod.rs` at line 1034.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Round-trip raw provenance and qualification. Never silently substitute exchange rates, dates or unknown classifications; a mapped row is not a booked transaction. Expose the mapped local interfaces: `completeness_validation.rs`, `mapping_validation.rs`, `precision_validation.rs`, `semantic_binding.rs`. Importing does not call a provider, dispatch delivery or apply effects. Verify the declared composition of these previously qualified child contracts: `completeness_validation.rs`, `mapping_validation.rs`, `precision_validation.rs`, `semantic_binding.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
authorized source documents and mapping edition
   ↓
Src Transformation Validation interface composition
   ↓
typed import staging and business-owner intake
~~~

# Scalability

No semantic limit is imposed on eligible transformation / validation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnknownMapping`, `InvalidUnit`, `RequiredFieldMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_row_id`, `mapping_revision`, `original_value`, `unit_code`, `row_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Three rows include valid amount, checked zero and malformed number. Retain all file references; stage two explicitly and reject only the malformed row without posting. For this module, compare closure over `completeness_validation.rs`, `mapping_validation.rs`, `precision_validation.rs`, `semantic_binding.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
