# Contracts: `src/commercial/contracts`

Design only. No Rust file named here exists and every test is **NotRun**. This one page specifies every file in the folder. Governed by [the master design](../../../APPLICATION-DESIGN.md).

## Purpose and scope

An agreement from draft to end. The owner is `domains/contracts`.

What `_binding`, `_observation`, `_coordination` and `_completion` mean in a file name is defined once, in [Use cases](../../use_cases/mod.rs.md).

## Files

| File | What it does |
| --- | --- |
| `contract_preparation.rs` | Draft from a template or by hand. |
| `contract_review.rs` | Comments on one version. |
| `contract_approval.rs` | Permission to sign that version. |
| `signature_binding.rs` | Who signed what, through Documents. |
| `obligation_binding.rs` | What each side must do, and when. |
| `performance_evidence.rs` | Proof that it was done. |
| `contract_amendment.rs` | A change signed by all sides. The original stays. |
| `contract_completion.rs` | All duties met, or ended early with the reason. |
| `financial_effect_binding.rs` | What the agreement means for the accounts, asked of Accounting. |

Each `mod.rs` in this folder declares its files and holds no logic. Names of types and functions are provisional.

## Rules

- Signing by itself usually posts nothing.
- A signature applies to one exact version. Change a word and it does not apply.
- A renewal date is a reminder, unless the agreement says it renews itself.

## Errors

`SignatureMissing(party)`, `VersionChanged`, `ObligationOverdue`.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| CTR-01 | Text changed after the first signature | Earlier signature no longer counts |
| CTR-02 | Signed, nothing delivered | No journal |
| CTR-03 | One party has not signed | Not in force |
