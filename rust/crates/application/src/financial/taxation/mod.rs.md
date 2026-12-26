# Taxation: `src/financial/taxation`

Design only. No Rust file named here exists and every test is **NotRun**. This one page specifies every file in the folder. Governed by [the master design](../../../APPLICATION-DESIGN.md).

## Purpose and scope

From tax on one line to a filed return. The owner is `domains/taxation`; rates and rules come from it, never from here.

What `_binding`, `_observation`, `_coordination` and `_completion` mean in a file name is defined once, in [Use cases](../../use_cases/mod.rs.md).

## Files

| File | What it does |
| --- | --- |
| `tax_context_binding.rs` | Facts that decide the tax: date, place, parties, kind of supply. |
| `jurisdiction_binding.rs` | Which authority's rules apply. |
| `tax_treatment_binding.rs` | Taxed, zero-rated, exempt, outside scope, or withheld. |
| `tax_calculation_binding.rs` | The amount, with rate and rule revision. |
| `tax_recognition.rs` | Post it to the right tax account, by purpose. |
| `tax_return_preparation.rs` | Gather a period's figures into a draft return. |
| `tax_return_review.rs` | A person checks and accepts the draft. |
| `tax_submission_binding.rs` | Record filing, or send through an approved integration. |
| `tax_payment_observation.rs` | Evidence of payment or refund. |
| `tax_adjustment.rs` | An assessment or a correction to a past return. |
| `tax_reconciliation.rs` | The return against the tax ledger. |

Each `mod.rs` in this folder declares its files and holds no logic. Names of types and functions are provisional.

## Rules

- The rate is the one in force on the date that counts for tax, not today's.
- A figure on a return can be followed to the entries behind it.
- An entry added after filing goes to an adjustment. The filed return is not changed.
- "Prepared", "reviewed", "filed" and "accepted by the authority" are four states.

## Errors

`RateMissing(tax, date)`, `JurisdictionUnclear`, `ReturnAlreadyFiled`, `ReviewRequired`.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| TAX-01 | Rate changed on 1 March; invoice dated 28 February, entered in April | February's rate |
| TAX-02 | Late entry for a filed period | Adjustment; the filed return unchanged |
| TAX-03 | Submission sent, no answer from the authority | `Uncertain`, not "filed" |
| TAX-04 | Zero-rated and exempt sales | Reported in separate boxes |
