# Cost of capital facade

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The sums are in `vimbai_capital_valuation::capital_returns`, in exact decimals, and this file only passes them on. The list of rates by name is here. Addresses `cost-of-capital-*`.

Pinned source: [rust/crates/calculations/cost_accounting/src/cost_of_capital.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/cost_accounting/src/cost_of_capital.rs). Git blob `66581c695c3ebfdc21ceb5a9472e24d24e28f2a0`.

**Observed at the pin.** Reexports capital_returns arithmetic and provides static standard_rates descriptions.

**Implementation and preservation contract.** Keep one implementation owner and label static descriptions as not recent rates or investment advice.

**Acceptance and floor.** Compare reexports and direct calls; repeated table output deterministic.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-098-CALCULATIONS-COVERAGE.md).


## Cost of capital legacy behavior and qualified evidence

### Ownership

This file owns the cost of capital interface compatibility and its qualified result evidence in this module. The pinned source anchor is `rust/crates/calculations/cost_accounting/src/cost_of_capital.rs`, line 21. Preserve its existing compatibility behavior.

### Does not own

This file does not own other crates’ authoritative state, external execution or universal rollout approval.

### Invariants

Preserve pinned observable compatibility. Reexports capital_returns arithmetic and provides static standard_rates descriptions. Keep provenance and qualified result state explicit.

### Integration

~~~text
Scoped owner inputs and pinned module behavior
   ↓
Cost of capital legacy behavior and qualified evidence
   ↓
Cost of capital result reader and synthetic compatibility harness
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

**Proposed; NotRun.** Compare reexports and direct calls; repeated table output deterministic. Verify legacy compatibility separately and do not report an effect absent owner evidence.
