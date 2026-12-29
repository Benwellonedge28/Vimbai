## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: the first user names a standard and edition on a report, and needs none of this; requirements, conformance and amendments wait for a standard whose requirements may be held, which waits on permission from its publisher.

<!-- Standards canonical representation contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the canonical representation contract for Standards `integrity`. The planned target `src/integrity/canonical_representation.rs` appears in the pinned master at source line 913.

# Does not own

This file does not own regulation, approval or verification of legal compliance, copyrighted source text, Accounting recognition or posting; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Keep catalogue visibility distinct from reproduction rights and actual package verification. Diagnostics use redacted fixture references; no reproduction of restricted standards content. For canonical representation, bound the integrity record to its stable identifier, edition and explicit scope. Unknown and missing source data cannot become authoritative defaults.

# Integration

~~~text
source provenance and permitted publication metadata
   ↓
Standards canonical representation contract
   ↓
authorized readers and verification
~~~

# Scalability

No semantic limit is imposed on eligible canonical representation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RightsDenied`, `ContentUnverified`, `IncompleteEvidence`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_ref`, `licence_scope`, `evidence_revision`, `verification_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** An edition is publicly identified but redistribution rights are restricted: export citation metadata only and do not attach publication text. Verify the canonical representation result tracks its own scoped evidence; an unavailable owner result stays unresolved.
