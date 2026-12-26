# Ownership: `src/financial/ownership`

Design only. No Rust file named here exists and every test is **NotRun**. This one page specifies every file in the folder. Governed by [the master design](../../../APPLICATION-DESIGN.md).

## Purpose and scope

Who owns the business. `domains/ownership` is designed and has no code, so these answer `CapabilityUnavailable` for now.

What `_binding`, `_observation`, `_coordination` and `_completion` mean in a file name is defined once, in [Use cases](../../use_cases/mod.rs.md).

## Files

| File | What it does |
| --- | --- |
| `ownership_registration.rs` | Record an owner and their share, with evidence. |
| `ownership_change.rs` | Transfer, new issue or exit, taking effect on a date. |
| `ownership_evidence_binding.rs` | Share certificate, deed or agreement. |
| `beneficial_ownership_binding.rs` | The person behind a company that owns. Evidence from Identity. |
| `financial_effect_binding.rs` | Whether the change moves money in this Book, asked of Equity. |

Each `mod.rs` in this folder declares its files and holds no logic. Names of types and functions are provisional.

## Rules

- Shares on any date add up to the whole, or the difference is shown.
- A sale between two owners changes the register and posts nothing in the company's Book.
- Being a member of the Book is not being an owner of the business. Neither implies the other.

## Errors

`SharesDoNotAddUp`, `EvidenceMissing`, `OwnerUnknown`.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| OWN-01 | A sells half to B | Register changes; no journal |
| OWN-02 | Shares total 105% | `SharesDoNotAddUp` |
| OWN-03 | Ownership asked for as at last year | Last year's register |
