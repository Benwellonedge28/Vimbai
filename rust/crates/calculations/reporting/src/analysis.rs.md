# Read-only reporting diagnostics

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Addresses `bank-fees-analyze`, `kpi-tracking-track` and `interest-coverage-analyze`.

| Rule | Where it is tested |
| --- | --- |
| Charges are added up by kind, in the order the kinds were sent, with the five largest | `charges_are_added_up_by_kind` |
| A cheap bank needs no advice; without a balance there is no ratio to it | `a_cheap_bank_needs_no_advice` |
| A goal is on track, at risk from 90%, or below target; without a last figure there is no trend | `a_goal_is_reached_or_not` |
| `lower_is_better` is for costs, or customers that leave | `less_can_be_better` |
| A goal of zero has no part, and is not in the average | `a_goal_of_zero_has_no_part` |
| Every digit is kept, and an unreadable figure is refused | `every_digit_of_a_goal_is_kept` |
| The profit covers the interest, the repayments and the leases; `covenant_limits` are those of the lender | `the_profit_covers_what_is_to_be_paid` |
| A thin profit breaks the conditions | `a_thin_profit_breaks_the_conditions` |
| With nothing to pay the conditions are met. They were broken before | `with_nothing_to_pay_there_is_nothing_to_cover` |

Pinned source: [rust/crates/calculations/reporting/src/analysis.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/reporting/src/analysis.rs). Git blob `236645fc0ed2e3d34b6ce279d4e7af8566dd6f09`.

**Observed at the pin.** Bank fees preserve first-seen categories and stable top-five ranking; KPI bands 100 and90 percent; suspense effects and debt-service flags use distinct fixed conventions.

**Implementation and preservation contract.** Preserve labels, order, thresholds and rounding of legacy outputs. A fee recommendation, corrective estimate or benchmark is not actual settlement or Ledger authority.

**Acceptance and floor.** Tie top-five ranking and shortfall display, zero denominator, doubled reversal effect, and coverage thresholds around2 and4.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-097-CALCULATIONS-COVERAGE.md).


## Analysis compatibility and qualified results

### Ownership

This file owns the source-backed compatibility requirements and scoped output semantics of analysis. The pinned source anchor is `rust/crates/calculations/reporting/src/analysis.rs`, line 30. Preserve its existing compatibility behavior.

### Does not own

This file does not own other owner state, an external provider operation, Accounting approval, or execution of an investment, purchase, settlement, posting, or filing.

### Invariants

Preserve legacy observations as distinct compatibility behavior. Bank fees preserve first-seen categories and stable top-five ranking; KPI bands 100 and90 percent; suspense effects and debt-service flags use distinct fixed conventions. A synthetic fallback or incomplete basis must be identifiable and cannot become a qualified externally owned effect.

### Integration

~~~text
Typed synthetic cases with explicit effective cutoff and evidence version
   ↓
Analysis compatibility and qualified results
   ↓
Scoped analysis compatibility harness and independently qualified result reader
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

**Proposed; NotRun.** Pin this synthetic compatibility case: Tie top-five ranking and shortfall display, zero denominator, doubled reversal effect, and coverage thresholds around2 and4. Compare the qualified projection without applying an external effect; preserve any legacy fallback as explicitly unqualified.
