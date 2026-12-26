# Allocation and rationing compatibility

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Addresses `asset-allocation-allocate` and `portfolio-optimization-optimize`. Choosing projects by a score moved on 2026-12-26 to [capital_budgeting.rs](capital_budgeting.rs.md), with the same address.

| Rule | Where it is tested |
| --- | --- |
| What to move to reach the parts of a profile; an unknown profile counts as moderate, and it is said | `what_to_move_for_a_profile` |
| The tactical part is 1.05 or 0.95 times the target, in hundredths for every profile, and `tactical_total` shows what it comes to | `the_tactical_part_is_in_hundredths_for_everyone` |
| A portfolio of nothing is refused; another kind of holding is named | `a_portfolio_of_nothing_is_refused_and_another_kind_is_named` |
| The same in every asset, with the risk of its real returns | `the_same_in_every_asset` |
| A return or a risk nobody sent is null and named | `a_risk_nobody_sent_is_not_made_up` |

Until 2026-12-26 the tactical part was multiplied by 105 for an aggressive investor and by 0.95 for the others. The first came out in hundredths and was right; the others were a hundred times too low.

Pinned source: [rust/crates/calculations/capital_valuation/src/allocation.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/capital_valuation/src/allocation.rs). Git blob `28baafa2a445a273d10d81512f66030e4613015d`.

**Observed at the pin.** tactical_allocation multiplies aggressive weights by105 and others by.95; rationing greedily ranks NPV×.6 plus strategic value×4000 and models IRR via eight-step ladder.

**Implementation and preservation contract.** Preserve anomalous scale and greedy ordering without implying optimal investment or authorization.

**Acceptance and floor.** Weight10 gives1050 versus9.5; limited budget selects top-ranked affordable item, no actual capital allocation.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-100-CALCULATIONS-COVERAGE.md).


## Allocation compatibility and qualified results

### Ownership

This file owns the source-backed compatibility requirements and scoped output semantics of allocation. The pinned source anchor is `rust/crates/calculations/capital_valuation/src/allocation.rs`, line 21. Preserve its existing compatibility behavior.

### Does not own

This file does not own other owner state, an external provider operation, Accounting approval, or execution of an investment, purchase, settlement, posting, or filing.

### Invariants

Preserve legacy observations as distinct compatibility behavior. tactical_allocation multiplies aggressive weights by105 and others by.95; rationing greedily ranks NPV×.6 plus strategic value×4000 and models IRR via eight-step ladder. A synthetic fallback or incomplete basis must be identifiable and cannot become a qualified externally owned effect.

### Integration

~~~text
Typed synthetic cases with explicit effective cutoff and evidence version
   ↓
Allocation compatibility and qualified results
   ↓
Scoped allocation compatibility harness and independently qualified result reader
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

**Proposed; NotRun.** Pin this synthetic compatibility case: Weight10 gives1050 versus9.5; limited budget selects top-ranked affordable item, no actual capital allocation. Compare the qualified projection without applying an external effect; preserve any legacy fallback as explicitly unqualified.
