# Marginal costs and contribution

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Addresses `marginal-costing-*`.

| Rule | Where it is tested |
| --- | --- |
| A cost with a fixed and a variable part | `a_cost_with_a_fixed_and_a_variable_part` |
| A statement with the variable costs first, with every digit | `a_statement_with_the_variable_costs_first` |
| What a product brings in; without a price there is no ratio | `what_a_product_brings_in` |
| A forecast takes the fixed costs off once | `a_forecast_takes_the_fixed_costs_off_once` |

Pinned source: [rust/crates/calculations/cost_accounting/src/marginal.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/cost_accounting/src/marginal.rs). Git blob `967d36c322e591bde647b51551f0dd465b6516e9`.

**Observed at the pin.** marginal_cost_item sums variable/fixed with positive unit guard; income_statement subtracts variable and fixed; contribution_analysis and forecast_profit use price less variable unit cost.

**Implementation and preservation contract.** Keep breakdown order and percent/denominator convention; no recognized revenue or expense posting.

**Acceptance and floor.** Variable30 fixed10 units3 yields40 and variable/unit10; price10 cost6 units5 fixed8 gives contribution20 profit12.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-098-CALCULATIONS-COVERAGE.md).


## Marginal legacy behavior and qualified evidence

### Ownership

This file owns the marginal interface compatibility and its qualified result evidence in this module. The pinned source anchor is `rust/crates/calculations/cost_accounting/src/marginal.rs`, line 22. Preserve its existing compatibility behavior.

### Does not own

This file does not own other crates’ authoritative state, external execution or universal rollout approval.

### Invariants

Preserve pinned observable compatibility. marginal_cost_item sums variable/fixed with positive unit guard; income_statement subtracts variable and fixed; contribution_analysis and forecast_profit use price less variable unit cost. Keep provenance and qualified result state explicit.

### Integration

~~~text
Scoped owner inputs and pinned module behavior
   ↓
Marginal legacy behavior and qualified evidence
   ↓
Marginal result reader and synthetic compatibility harness
~~~

### Scalability

No semantic limit is imposed on scoped rows. Return capacity or incomplete state rather than silently truncate.

### Determinism

Freeze input edition, identity, applicable units and deterministic ordering at the owner boundary.

### Resource safety

Use safe Rust and bounded work; preserve prior authoritative records on error, stop or unavailable dependencies.

### Errors

Distinguish missing evidence, incompatible inputs, incomplete coverage and dependency unavailable.

### Serialization

Retain the current wire shape for compatibility; keep qualification and provenance explicit and distinguish missing from verified zero.

### Testing

**Proposed; NotRun.** Variable30 fixed10 units3 yields40 and variable/unit10; price10 cost6 units5 fixed8 gives contribution20 profit12. Verify legacy compatibility separately and do not report an effect absent owner evidence.
