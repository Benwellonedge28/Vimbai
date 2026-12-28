# Make or buy cost comparison

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Address `make-or-buy-analyze`, new on 2026-12-27.

| Rule | Where it is tested |
| --- | --- |
| What each way costs, with what the room could earn instead | `what_each_way_costs` |
| The costs are compared before rounding, and a tie is bought | `a_difference_below_a_cent_decides_and_a_tie_is_bought` |
| Nothing made has no cost for each | `nothing_made_has_no_cost_for_each` |

`fixed_overhead` is only what would stop if the part were bought.

Pinned source: [rust/crates/calculations/cost_accounting/src/make_or_buy.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/cost_accounting/src/make_or_buy.rs). Git blob `0a16b97b40cf8c3bd463feea9b321c8d52ca3126`.

**Observed at the pin.** Combines modeled make, buy and nonproduction costs; difference make−buy; strict cheaper selects MAKE, ties BUY; zero volume per-unit guard.

**Implementation and preservation contract.** Keep decision before rounding and qualitative ordering. Not purchase approval.

**Acceptance and floor.** Test exact tie, near ties with equal displayed cents, zero volume fixed costs and qualitative note.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-098-CALCULATIONS-COVERAGE.md).


## Make or buy compatibility and qualified results

### Ownership

This file owns the source-backed compatibility requirements and scoped output semantics of make or buy. The pinned source anchor is `rust/crates/calculations/cost_accounting/src/make_or_buy.rs`, line 9. Preserve its existing compatibility behavior.

### Does not own

This file does not own other owner state, an external provider operation, Accounting approval, or execution of an investment, purchase, settlement, posting, or filing.

### Invariants

Preserve legacy observations as distinct compatibility behavior. Combines modeled make, buy and nonproduction costs; difference make−buy; strict cheaper selects MAKE, ties BUY; zero volume per-unit guard. A synthetic fallback or incomplete basis must be identifiable and cannot become a qualified externally owned effect.

### Integration

~~~text
Typed synthetic cases with explicit effective cutoff and evidence version
   ↓
Make or buy compatibility and qualified results
   ↓
Scoped make or buy compatibility harness and independently qualified result reader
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

**Proposed; NotRun.** Pin this synthetic compatibility case: Test exact tie, near ties with equal displayed cents, zero volume fixed costs and qualitative note. Compare the qualified projection without applying an external effect; preserve any legacy fallback as explicitly unqualified.
