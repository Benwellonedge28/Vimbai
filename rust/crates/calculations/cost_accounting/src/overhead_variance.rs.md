# Capacity and overhead variance

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Addresses `overhead-variance-analyze`, `-over-or-under`, `-capacity` and `-treatment`, new on 2026-12-27. This is now the one place for them; [overhead.rs](overhead.rs.md) had a second copy.

| Rule | Where it is tested |
| --- | --- |
| Spending and volume come to the whole | `spending_and_volume_come_to_the_whole` |
| The larger part is the cause | `the_larger_part_is_the_cause` |
| As planned is neither over nor under | `as_planned_is_neither_over_nor_under` |
| A rate is needed when no units were planned | `a_rate_is_needed_when_no_units_were_planned` |
| More or less than was spent | `more_or_less_than_was_spent` |
| Room that is not used | `room_that_is_not_used` |
| What to do with the difference; nothing is written off here | `what_to_do_with_the_difference` |

Pinned source: [rust/crates/calculations/cost_accounting/src/overhead_variance.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/cost_accounting/src/overhead_variance.rs). Git blob `dd6241a2df2478db7a0a88f18e73c5b0f84b5ca8`.

**Observed at the pin.** Capacity uses rate×(actual−budget); comprehensive tracks absorbed−actual and separate spending/volume; adjustment reports net over−under plus treatment label.

**Implementation and preservation contract.** Preserve signs and zero under_absorbed; arbitrary supplied inputs may not reconcile and labels do not authorize write-offs.

**Acceptance and floor.** Rate5 capacity10/8 gives idle2, variance−10; equal absorbed/actual zero under_absorbed; over5 under8 net−3.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-098-CALCULATIONS-COVERAGE.md).


## Overhead variance compatibility and qualified results

### Ownership

This file owns the source-backed compatibility requirements and scoped output semantics of overhead variance. The pinned source anchor is `rust/crates/calculations/cost_accounting/src/overhead_variance.rs`, line 15. Preserve its existing compatibility behavior.

### Does not own

This file does not own other owner state, an external provider operation, Accounting approval, or execution of an investment, purchase, settlement, posting, or filing.

### Invariants

Preserve legacy observations as distinct compatibility behavior. Capacity uses rate×(actual−budget); comprehensive tracks absorbed−actual and separate spending/volume; adjustment reports net over−under plus treatment label. A synthetic fallback or incomplete basis must be identifiable and cannot become a qualified externally owned effect.

### Integration

~~~text
Typed synthetic cases with explicit effective cutoff and evidence version
   ↓
Overhead variance compatibility and qualified results
   ↓
Scoped overhead variance compatibility harness and independently qualified result reader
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

**Proposed; NotRun.** Pin this synthetic compatibility case: Rate5 capacity10/8 gives idle2, variance−10; equal absorbed/actual zero under_absorbed; over5 under8 net−3. Compare the qualified projection without applying an external effect; preserve any legacy fallback as explicitly unqualified.
