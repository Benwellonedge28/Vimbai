# Twelve-month cash projection

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The cash of twelve months, and what has to be borrowed. Exact decimals; amounts are answered as text with two decimal places.

| Rule | Where it is tested |
| --- | --- |
| Borrowing keeps the cash at the least amount allowed. The most to be borrowed is that of all months together, because it is still owed. Until 2026-12-26 it was the largest single month | `twelve_months_with_financing` |
| An amount without a quarter is refused by name. Until 2026-12-26 it was left out without a word | `an_amount_without_a_quarter_is_refused_by_name` |
| An amount marked with a quarter is spread evenly over its three months, to the cent. Until 2026-12-26 each month counted all of it | `a_quarter_is_spread_evenly_over_its_months` |
| Long amounts keep every digit, and an unreadable amount is refused. Before 2026-12-26 it counted as 0 | `a_long_amount_keeps_its_cent_and_an_unreadable_one_is_refused` |

An amount without a quarter in its `timing` is not counted, and the most to be borrowed is that of one month, not of all months together. Both are open points in the readiness register.

Pinned source: [rust/crates/calculations/budgeting/src/cash.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/budgeting/src/cash.rs). Git blob `447913e0ddaff243ada5455b3bb33823ed71efbe`.

**Observed at the pin.** prepare_cash_budget applies quarter timing tags and separates cumulative flows from financing-adjusted closing; absent numeric JSON values default zero.

**Implementation and preservation contract.** Model only; preserve financing, closing and cumulative concepts. No financing or settlement authority.

**Acceptance and floor.** Pinned first month closing5000 with financing5000 and cumulative0; cash receipts60000 payments90000 peak financing10000; Q4 starts month10.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-096-CALCULATIONS-COVERAGE.md).


## Cash compatibility and qualified results

### Ownership

This file owns the source-backed compatibility requirements and scoped output semantics of cash. The pinned source anchor is `rust/crates/calculations/budgeting/src/cash.rs`, line 10. Preserve its existing compatibility behavior.

### Does not own

This file does not own other owner state, an external provider operation, Accounting approval, or execution of an investment, purchase, settlement, posting, or filing.

### Invariants

Preserve legacy observations as distinct compatibility behavior. prepare_cash_budget applies quarter timing tags and separates cumulative flows from financing-adjusted closing; absent numeric JSON values default zero. A synthetic fallback or incomplete basis must be identifiable and cannot become a qualified externally owned effect.

### Integration

~~~text
Typed synthetic cases with explicit effective cutoff and evidence version
   ↓
Cash compatibility and qualified results
   ↓
Scoped cash compatibility harness and independently qualified result reader
~~~

### Scalability

No semantic limit is imposed on valid inputs. Process exact values according to an explicit work budget; surface incomplete scope without hiding rows.

### Determinism

Use versioned input, exact units, deterministic ordering and an explicit legacy-versus-qualified policy. Use the caller-supplied cutoff and preserve exact decimals.

### Resource safety

Use safe Rust and bounded memory. Run only synthetic compatibility fixtures; do not dispatch external orders or modify independently owned records.

### Errors

Keep absent basis, unsupported unit, qualified exact zero and source unavailability distinct; retain the original compatibility outcome.

### Serialization

Keep the existing supported wire shape; qualify scope, owner provenance and exact units independently from the legacy projection.

### Testing

**Proposed; NotRun.** Pin this synthetic compatibility case: Pinned first month closing5000 with financing5000 and cumulative0; cash receipts60000 payments90000 peak financing10000; Q4 starts month10. Compare the qualified projection without applying an external effect; preserve any legacy fallback as explicitly unqualified.
