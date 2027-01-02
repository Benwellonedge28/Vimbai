## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. What it would hold is `DistributionRights` in `licensing/distribution_rights.rs`.

<!-- Standards copyright reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the copyright reference contract for Standards `licensing`. The planned target `src/licensing/copyright_reference.rs` appears in the pinned master at source line 903.

# Does not own

This file does not own regulation, approval or verification of legal compliance, copyrighted source text, Accounting recognition or posting; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Keep catalogue visibility distinct from reproduction rights and actual package verification. Diagnostics use redacted fixture references; no reproduction of restricted standards content. For copyright reference, bound the licensing record to its stable identifier, edition and explicit scope. Unknown and missing source data cannot become authoritative defaults.

# Integration

~~~text
source provenance and permitted publication metadata
   ↓
Standards copyright reference contract
   ↓
authorized readers and verification
~~~

# Scalability

No semantic limit is imposed on eligible copyright reference work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RightsDenied`, `ContentUnverified`, `IncompleteEvidence`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_ref`, `licence_scope`, `evidence_revision`, `verification_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** An edition is publicly identified but redistribution rights are restricted: export citation metadata only and do not attach publication text. Verify the copyright reference result tracks its own scoped evidence; an unavailable owner result stays unresolved.
