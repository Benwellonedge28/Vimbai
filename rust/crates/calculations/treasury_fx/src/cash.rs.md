# Cash management estimates

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Where to put cash that is not needed, a bank reconciliation, and how well the bills are covered. Addresses `cash-optimization`, `bank-reconciliation` and
`liquidity-ratios`.

| Rule | Where it is tested |
| --- | --- |
| The best yield goes first, each instrument gets at most 30% of what is spare, and nothing is placed twice | `spare_cash_goes_to_the_best_yield_first_and_only_once` |
| An instrument is used only when its minimum is reached | `a_large_enough_part_reaches_the_minimum_and_none_leaves_no_yield` |
| The bank balance has to be sent. Books and bank agree only when nothing is left between them | `the_books_and_the_bank_are_brought_together` |
| The ratios are null without anything due soon, and `defensive_interval` without `daily_expenses` | `how_well_the_bills_are_covered` |

Pinned source: [rust/crates/calculations/treasury_fx/src/cash.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/treasury_fx/src/cash.rs). Git blob `ba8aaf35fa40b17611a12d67ff424a23e7eaa7ff`.

**Observed at the pin.** optimize_cash_flow floors excess, models alternatives; reconcile_bank models outstanding adjustments; calculate_liquidity_ratios uses Money and fixed burn50000.

**Implementation and preservation contract.** Preserve branches and label assumed burn and reconciliation assumptions; no actual balance verification or investment.

**Acceptance and floor.** Below-target excess0; compare missing and supplied bank balance, and ratio versus burn estimate.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-099-CALCULATIONS-COVERAGE.md).


## Cash compatibility and qualified results

### Ownership

This file owns the source-backed compatibility requirements and scoped output semantics of cash. The pinned source anchor is `rust/crates/calculations/treasury_fx/src/cash.rs`, line 16. Preserve its existing compatibility behavior.

### Does not own

This file does not own other owner state, an external provider operation, Accounting approval, or execution of an investment, purchase, settlement, posting, or filing.

### Invariants

Preserve legacy observations as distinct compatibility behavior. optimize_cash_flow floors excess, models alternatives; reconcile_bank models outstanding adjustments; calculate_liquidity_ratios uses Money and fixed burn50000. A synthetic fallback or incomplete basis must be identifiable and cannot become a qualified externally owned effect.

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

**Proposed; NotRun.** Pin this synthetic compatibility case: Below-target excess0; compare missing and supplied bank balance, and ratio versus burn estimate. Compare the qualified projection without applying an external effect; preserve any legacy fallback as explicitly unqualified.
