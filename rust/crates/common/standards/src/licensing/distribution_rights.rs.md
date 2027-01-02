## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

`DistributionRights` and `citation`: the title, issuer, edition and dates, and never the text, which the register does not hold.

| Rule | Where it is tested |
| --- | --- |
| A restricted standard gives a citation and never its text (S04) | `a_restricted_standard_gives_a_citation_and_never_its_text` in `registry/tests.rs` |

<!-- Distribution rights scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the distribution rights contract for Standards `licensing`. The pinned owner design declares `src/licensing/distribution_rights.rs` at line 904.

# Does not own

This file does not own trade decisions, application mutations, treatment or causal claims, or downstream authoritative posting.

# Invariants

Keep catalogue visibility distinct from reproduction rights and actual package verification. Diagnostics use redacted fixture references; no reproduction of restricted standards content. For distribution rights, bind approved publisher or competent owner, scope, effective interval and evidence. Publication alone creates no legal, commercial or reporting permission.

# Integration

~~~text
source provenance and permitted publication metadata
   ↓
Distribution rights scoped evidence
   ↓
authorized readers and verification
~~~

# Scalability

No semantic limit is imposed on eligible distribution rights work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RightsDenied`, `ContentUnverified`, `IncompleteEvidence`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_ref`, `licence_scope`, `evidence_revision`, `verification_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Source catalogue metadata records permission label for one region only. Preserve the stated scope and historical edition, with no automatic permission for unlisted consumers.
