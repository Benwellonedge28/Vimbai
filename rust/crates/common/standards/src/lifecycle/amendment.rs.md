## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built as files: an edition's issue and first day are on `StandardEdition`; drafts, withdrawals and reaffirmations wait for a first user.

# Ownership

This file owns the amendment contract for Standards `lifecycle`. The planned target `src/lifecycle/amendment.rs` appears in the [pinned master](../../STANDARDS-DESIGN.md) at source line 556.


Exact planned placement: [pinned master](../../STANDARDS-DESIGN.md) at source line 556; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own regulation, approval or verification of legal compliance, copyrighted source text, Accounting recognition or posting.

# Invariants

Publication, adoption, precedence and applicability are separate. Pin effective and knowledge times; do not infer statutory obligation or rewrite a prior close. For amendment, distinguish effective dates, publication time and knowledge cutoff. Preserve old records and link successor editions; never silently recompute a historic output.

Reconciliation rule: An amendment descriptor retains predecessor and effective interval without rewriting earlier editions.

# Integration

```text
approved adoption decision and source publication edition
   ↓
amendment
   ↓
applicability lookup and policy review
```

Preserve original scoped source and exact evidence; identified, sourced, mapped, approved, and independently qualified are distinct.

# Scalability

No semantic limit is imposed on eligible amendment work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ApplicabilityUnresolved`, `EditionConflict`, `AdoptionMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `edition_id`, `publication_ref`, `valid_from`, `recorded_at`, `precedence_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific acceptance (NotRun): Query historical edition E1 after amendment E2 becomes recorded; retain E1 content and linked amendment reference.

Apply [S02](../../STANDARDS-ACCEPTANCE-172.md#s02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
