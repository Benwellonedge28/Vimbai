# Basis-weighted apportionment

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Addresses `overhead-apportionment-apportion` and `overhead-apportionment-batch`; the second is new on 2026-12-27.

| Rule | Where it is tested |
| --- | --- |
| A cost is shared by the basis, and a centre without a figure is named | `a_cost_is_shared_by_the_basis` |
| The parts come to the whole, to the cent | `the_parts_come_to_the_whole` |
| Without a basis the amount is in `unapportioned` | `without_a_basis_nothing_is_shared` |
| A figure that cannot be read, or is below zero, is refused | `a_figure_that_cannot_be_read_is_refused` |
| Several costs, each by their own basis | `several_costs_each_by_their_own_basis` |

Rules that are kept, and results that are saved, are in `rust/crates/domains/costing/src/basis_apportionment.rs`.

Pinned source: [rust/crates/calculations/cost_accounting/src/overhead_apportionment.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/cost_accounting/src/overhead_apportionment.rs). Git blob `16b14e1c85fe0df05ebdd86fb0bebf51386452b1`.

**Observed at the pin.** Sums selected flattened basis, absent value zero; positive total emits every centre including zero-basis rows, all-zero emits none; batch preserves order.

**Implementation and preservation contract.** Preserve actual implementation over contradictory comment. Separate compatibility weighting from exact authoritative allocation.

**Acceptance and floor.** USD100 over3,1,missing yields75,25,0; all-zero no rows; batch period/order retained.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-098-CALCULATIONS-COVERAGE.md).


## Overhead apportionment compatibility and qualified results

### Ownership

This file owns the source-backed compatibility requirements and scoped output semantics of overhead apportionment. The pinned source anchor is `rust/crates/calculations/cost_accounting/src/overhead_apportionment.rs`, line 8. Preserve its existing compatibility behavior.

### Does not own

This file does not own other owner state, an external provider operation, Accounting approval, or execution of an investment, purchase, settlement, posting, or filing.

### Invariants

Preserve legacy observations as distinct compatibility behavior. Sums selected flattened basis, absent value zero; positive total emits every centre including zero-basis rows, all-zero emits none; batch preserves order. A synthetic fallback or incomplete basis must be identifiable and cannot become a qualified externally owned effect.

### Integration

~~~text
Typed synthetic cases with explicit effective cutoff and evidence version
   ↓
Overhead apportionment compatibility and qualified results
   ↓
Scoped overhead apportionment compatibility harness and independently qualified result reader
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

**Proposed; NotRun.** Pin this synthetic compatibility case: USD100 over3,1,missing yields75,25,0; all-zero no rows; batch period/order retained. Compare the qualified projection without applying an external effect; preserve any legacy fallback as explicitly unqualified.
