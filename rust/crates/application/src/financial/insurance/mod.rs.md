# Insurance: `src/financial/insurance`

Design only. No Rust file named here exists and every test is **NotRun**. This one page specifies every file in the folder. Governed by [the master design](../../../APPLICATION-DESIGN.md).

## Purpose and scope

Policies the Book holds, and policies it writes if it is an insurer. `domains/insurance` is designed and has no code.

What `_binding`, `_observation`, `_coordination` and `_completion` mean in a file name is defined once, in [Use cases](../../use_cases/mod.rs.md).

## Files

| File | What it does |
| --- | --- |
| `policy_recognition.rs` | Record a policy held or written. The two are different kinds. |
| `premium_binding.rs` | Premium and the periods it covers. |
| `coverage_binding.rs` | What is covered, to what limit, on which dates. |
| `claim_coordination.rs` | From event to settlement. |
| `reserve_binding.rs` | For an insurer: expected cost of claims, from Actuarial. |
| `reinsurance_binding.rs` | For an insurer: cover it has bought. |
| `settlement_observation.rs` | Evidence that a claim was paid. |
| `insurance_reporting_binding.rs` | Figures for the insurance reports. |

Each `mod.rs` in this folder declares its files and holds no logic. Names of types and functions are provisional.

## Rules

- A premium paid for a year is a prepayment and is released by period.
- Income from a claim is recorded when Accounting judges it certain enough, not when the claim is sent.
- An event outside the cover dates is refused by the owner, with the dates.

## Errors

`NotCovered(reason)`, `PolicyLapsed`, `ClaimAlreadySettled`.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| INS-01 | Claim sent, no answer yet | No income recorded |
| INS-02 | Event the day after the policy ended | `NotCovered` |
| INS-03 | Annual premium of 1,200.00 | 100.00 each month |
