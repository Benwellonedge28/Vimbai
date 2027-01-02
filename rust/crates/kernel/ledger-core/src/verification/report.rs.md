# src/verification/report.rs

## As built, 2027-01-01

A verification report: each required check with its own result and what it covered. It is never reduced to one yes or no.

| Rule | Where it is tested |
| --- | --- |
| The report keeps each check and names those not run | `the_report_keeps_each_check_and_names_those_not_run` in this file |

## The design

<!-- Ledger Core report; planned design only, no implementation claimed. -->

# Ownership

This file owns the Ledger Core `verification/report` contract for financial assurance consumer. Its implementation or test destination, `rust/crates/kernel/ledger-core/src/verification/report.rs`, is planned in the pinned crate design and is not implemented at this commit.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Return exact status per required check with safe context and coverage, not just boolean success. A single verified artifact or predicate does not qualify whole-history or posting assurance.

# Integration

~~~text
plan-bound authorized owner facts and immutable journal data
   ↓
Ledger Core report
   ↓
financial assurance consumer
~~~

# Scalability

No semantic limit is imposed on eligible scoped verification work. Separate completed and missing checks, release acquired leases, and avoid partially qualified promotion. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Separate completed and missing checks, release acquired leases, and avoid partially qualified promotion. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for IncompatibleEvidence, PredicateFailed, NotRun. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with PlanEdition, ScopedEvidence, ActualGrade, Coverage, CheckStatus. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

**Proposed; NotRun.** LC99-10 acceptance (NotRun). In this module, leave a mandatory owner proof unavailable while other narrow checks pass. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes. Named owner fixture LC99-10: Given: One integrity check and all visible amounts pass, but a required owner posting receipt and one expected interval are missing. Expected: No whole-history or committed grade; keep narrow pass, missing receipt and incomplete intervals independent.
