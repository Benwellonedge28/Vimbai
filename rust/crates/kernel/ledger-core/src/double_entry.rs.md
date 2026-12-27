# double_entry.rs design contract

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

| Rule | Where it is tested |
| --- | --- |
| Lines, totals and errors are `Money`, and the two sides have to be equal, however large they are and however small the difference | `the_smallest_difference_is_out_of_balance_at_any_size` |
| A report is written with every digit | `a_report_is_written_with_every_digit` |
| Lines and pairs give the same answer, because one function decides | `both_doors_into_the_ledger_give_the_same_answer` in `rust/tests/financial-integrity/tests/properties.rs` |

Until 2026-12-27 a line held binary fractions and was read to ten places (`LEDGER_SCALE`), and the exact check had a second name, `validate_exact_lines`. There is one now: `validate_money_lines`.

**Contract:** TRUST6-108 · **Owner lane:** Ledger Core · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/kernel/ledger-core/src/double_entry.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Keep exact Money validation separate from compatibility input conversion. Require exact equality of debit and credit in their admitted representation.

## Boundary and compatibility

Core owns exact journal validation, reversal rules and integrity primitives under the pinned responsibility split. Pure validation is not evidence of a committed writer effect. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

InvalidMovement on imbalance; never round to pass. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-108-A1

Exact debits 0.10 plus 0.20 match 0.30 and refuse credit 0.29. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 101 readiness rider: Pure scoped balance check

[Review scope](../../../../../review/BATCH-101-READINESS-DEPTH.md). Source-path identity: pinned blob `16c54f9c3e16f6af4c693f9d31a2503030928714`. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Ledger Core verifies arithmetic; Ledger Services confirms actual posting.

**Typed input and preconditions:** JournalIntentId, Lines(AccountRef, Side, Money, Currency), BalancePolicyRev.

**Required result:** Validate per declared same-currency requirement, without persistence. Foreign currency needs explicitly approved conversion evidence in a qualified profile.

**Failure/no-effect boundary:** No rounding or auto-plug for discrepancy; return exact mismatch separately from any writer disposition.

**Acceptance cases (NotRun):**

- B101-02-A: Debit .10+.20 equals credit .30.
- B101-02-B: A one-minor-unit difference and unsupported currency mix both fail before effects.


## Exact movement validation before declaring balance

### Ownership

This file owns pure journal line structural and exact balance assessment.

### Does not own

This file does not own assigning accounts, choosing FX, commit, or receipt generation.

### Invariants

Keep legacy tolerance surface separate. Qualified exact validation requires structurally admitted account/currency-typed inputs and nonnegative mutually exclusive movements before comparing totals. No movement, missing value or mixed currencies without qualified prior conversion cannot be reported balanced. A balanced structural result is not admission to post.

### Integration

~~~text
Canonical owner-supplied typed journal lines
   ↓
Exact movement validation before declaring balance
   ↓
Ledger admission and diagnostic clients
~~~

### Scalability

Stream a qualified large set and retain invalid-line detail under configured limit without turning a partial scan into valid.

### Determinism

Evaluate exact amounts and stable line IDs, not presentation precision or line arrival order.

### Resource safety

Use exact Money and checked resources; stop safely on unsupported precision.

### Errors

MissingLineAmount, CurrencyScopeMismatch, UnbalancedExact.

### Serialization

Per-line identity and rejection code, exact totals and currency basis, validation status only.

### Testing

**Proposed; NotRun.** Two lines differing by an amount below legacy tolerance fail exact balance; null differs from explicit zero and neither can manufacture a balancing movement.
