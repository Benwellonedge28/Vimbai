# posting/commitment_plan.rs

## As built, 2027-01-01

The last thing the ledger kernel produces before storage: what to write and what must still be true when it is written. It is made only from a validated intent, its fields cannot be set from outside, and it is not a receipt.

| Rule | Where it is tested |
| --- | --- |
| The same inputs give the same plan and another amount another payload | `the_same_inputs_give_the_same_plan_and_another_amount_another_payload` in this file |

## The design

Design only. The Rust file does not exist and every test is **NotRun**. [LEDGER-DESIGN.md](../../LEDGER-DESIGN.md) gained this file
in its section "How the two halves fit together"; the reconciled half requires it in section 88.44.

## Purpose and scope

The last thing Ledger Core produces before storage: an exact, unchangeable instruction saying what to write and what must still be
true when it is written. It is not a receipt and not proof that anything was saved. Database executes it. Application carries it.

It is one of four separate types, and none can stand in for another:

| Type | File | Says |
| --- | --- | --- |
| Validated intent | `posting/validated_intent.rs` | the request passed every check against a given state |
| **Commitment plan** | this file | these effects, if this state still holds |
| Receipt | `transaction/receipt.rs` | the database saved them |
| Outcome check | `transaction/verification/outcome.rs` | the receipt matches the plan |

## Contents

| Part | Source |
| --- | --- |
| Operation identity and payload digest | `transaction/idempotency` |
| Scope: Book, and organisation where there is one | validated intent |
| Every effect, as one complete group | `posting/effect_set.rs`, `transaction/atomic_group.rs` |
| Expected head commitment and next sequence | validated intent |
| New commitment for each journal | `integrity/commitment.rs` |
| Every fact read while validating, with its revision: accounts, period, policy, authority, and checks that something does **not** exist | `concurrency_contracts/write_effects.rs` and the validated intent |
| Entry being reversed, and that it must not already have a reversal | `corrections/reversal` |
| Format, algorithm and rule-set versions | `canonicalisation/version.rs` |

## Interface

`prepare(validated, group, budget) -> Result<CommitmentPlan, PlanError>` is the only way to make one. Fields are private and read
only. There is no `Default`, no public literal, and no `Deserialize`: a plan read from outside is evidence to validate again, never
a plan. Names are provisional until the crate's public interface is approved.

Errors: `IncompleteEffects`, `StaleValidation`, `ScopeMismatch`, `UnsupportedVersion`, `BudgetExhausted`. Errors carry ids, not
amounts.

## Invariants

- Built only from a validated intent, with exactly the effects that were validated.
- All effects or none. A balanced total cannot hide a missing or unbalanced journal (LC-001, LC-024).
- Each journal balances exactly by itself. The plan carries results; it does not calculate the balance again (LC-008).
- Preparing twice from the same inputs gives the same plan.
- Preparing has no effect outside memory. The recording time is supplied by the caller.

## What Database must do with it

In one transaction: re-check every expected fact, the head and the operation identity; write every effect; advance the head; store
the receipt. If any check fails, write nothing. If the operation is already saved with the same payload digest, return the first
receipt. If the digest differs, refuse. A lost reply is an unknown result: look the operation up before trying again.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| PLN-01 | Period closed between preparing and saving | nothing written, reported as stale |
| PLN-02 | Two plans for the same head, saved together | one succeeds, one reports a conflict |
| PLN-03 | Reply lost, then the same operation sent again | original receipt, one journal |
| PLN-04 | Same operation, one amount changed | refused |
| PLN-05 | One effect dropped from the group | `IncompleteEffects` |
| PLN-06 | Code outside the module tries to build or deserialize a plan | does not compile |
| PLN-07 | Two reversals of one entry at once | one succeeds |
| PLN-08 | Plan offered where a receipt is required | does not compile |

PLN-01 to PLN-04 and PLN-07 run in the Database suite on SQLite and PostgreSQL. **Ready to freeze when** its three prerequisites,
`validated_intent.rs`, `atomic_group.rs` and `write_effects.rs`, are frozen.
