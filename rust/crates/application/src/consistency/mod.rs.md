# Consistency: `src/consistency`

Design only. No Rust file named here exists and every test is **NotRun**. This one page specifies every file in the folder. Governed by [the master design](../../APPLICATION-DESIGN.md).

## Purpose and scope

Rules that span two parts and that neither part can check alone.

## Files

| File | What it does |
| --- | --- |
| `consistency_requirement.rs` | A named rule, the parts it concerns, and when it must hold: always, or once complete. |
| `consistency_verification.rs` | Evaluates requirements for one operation. Reads only. |
| `cross_component_invariant.rs` | The list of such rules, each with an id used in tests. |
| `financial/commitment_consistency.rs` | A document, payroll run or asset shown as posted has a verified receipt. |
| `financial/recognition_consistency.rs` | The document's amount equals what Accounting recognised, or the difference is explained (tax, discount, exchange). |
| `financial/reporting_consistency.rs` | Figures shown together come from the same checkpoint. |
| `references/reference_validation.rs` | A referenced record exists and is of the expected kind. |
| `references/revision_validation.rs` | The record has not changed since it was read. |
| `references/scope_consistency.rs` | Every record in one operation belongs to the scope the operation was given. |
| `reconciliation/consistency_gap.rs` | A broken rule: which, the records on both sides, and since when. |
| `reconciliation/reconciliation_binding.rs` | Opens a reconciliation for a gap. It does not repair anything itself. |

Each `mod.rs` in this folder declares its files and holds no logic. Names of types and functions are provisional.

## Rules

- A gap is reported and kept until resolved. Hiding it would make a wrong figure look right.
- This folder never writes to either side to make them agree.
- Comparison of money is exact. A one-cent difference is a gap.

## Errors

`ReferenceMissing`, `RevisionChanged`, `ScopeMismatch`, `Gap(requirement)`.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| CNS-01 | Invoice marked posted, no receipt | Gap on commitment |
| CNS-02 | Invoice 100.00, recognised 99.99, no explanation | Gap of 0.01 |
| CNS-03 | Profit from checkpoint 10, cash from checkpoint 12 | Refused as one report |
| CNS-04 | Line refers to a customer in another Book | `ScopeMismatch` |
