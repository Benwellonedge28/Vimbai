# Liabilities: `src/financial/liabilities`

Design only. No Rust file named here exists and every test is **NotRun**. This one page specifies every file in the folder. Governed by [the master design](../../../APPLICATION-DESIGN.md).

## Purpose and scope

What the Book owes other than supplier bills. `domains/liabilities` is designed and has no code; loans are in `domains/treasury/src/debt_management.rs`.

What `_binding`, `_observation`, `_coordination` and `_completion` mean in a file name is defined once, in [Use cases](../../use_cases/mod.rs.md).

## Files

| File | What it does |
| --- | --- |
| `liability_recognition.rs` | Record a new obligation when Accounting says it exists. |
| `liability_measurement_binding.rs` | Its amount now, from the owner's calculation. |
| `liability_adjustment.rs` | Change the estimate, with the reason. Past periods are not rewritten. |
| `debt_restructuring.rs` | New terms on an existing debt. Accounting decides whether it is the same debt or a new one. |
| `provision_coordination.rs` | Recognise, use and release a provision. |
| `contingent_liability_binding.rs` | A possible obligation: disclosed, not posted. |
| `settlement_observation.rs` | Evidence that some or all was paid. |
| `liability_derecognition.rs` | Remove it when paid, cancelled or expired, with the evidence. |

Each `mod.rs` in this folder declares its files and holds no logic. Names of types and functions are provisional.

## Rules

- "Possible", "probable" and "certain" are the owner's judgement and are recorded with who made it.
- A provision is used only for what it was made for.
- Paying part never removes the whole.

## Errors

`ObligationUncertain`, `ExceedsOutstanding`, `EvidenceMissing`.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| LIA-01 | Lawsuit judged possible | Disclosure; no journal |
| LIA-02 | Payment larger than what is owed | `ExceedsOutstanding` |
| LIA-03 | Unused provision released | One journal, linked to the original |
