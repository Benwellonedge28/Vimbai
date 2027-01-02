## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built as files: each scheme carries its source in `schemes/scheme.rs`, and a Book's rows say who said it and when.

<!-- Classification verification status contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the verification status contract for Classification `provenance`. The planned target `src/provenance/verification_status.rs` appears in the pinned master at source line 819.

# Does not own

This file does not own accounting chart rules, authorizations, jurisdiction policy, commodity ownership or source dataset publication; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Schema validity and genuine owner evidence are distinct; retain unresolved inputs and refuse false zero or pass. For verification status, bound the provenance record to its stable identifier, edition and explicit scope. Unknown and missing source data cannot become authoritative defaults.

# Integration

~~~text
reviewed code source evidence and isolated fixtures
   ↓
Classification verification status contract
   ↓
verification and authorized diagnostics
~~~

# Scalability

No semantic limit is imposed on eligible verification status work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SourceUnverified`, `NotRun`, `InputMalformed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_ref`, `scope_ref`, `input_revision`, `verification_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A valid formatted code belongs to an unverified source edition. Preserve evidence reference but refuse classification qualification. Verify the verification status result tracks its own scoped evidence; an unavailable owner result stays unresolved.
