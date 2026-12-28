# Absorption costing and pricing

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Moved on 2026-12-27 to `rust/crates/domains/costing/src/absorption.rs`, which has the same three sums in exact decimals and saves product costs. No address used this file.

Pinned source: [rust/crates/calculations/cost_accounting/src/absorption.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/cost_accounting/src/absorption.rs). Git blob `8424b0713c6b51c1472e46b05a67f219abaf4457`.

**Observed at the pin.** product_cost sums direct materials labor and expenses then manufacturing overhead; overhead_absorption divides by positive base; cost_plus_pricing applies percent markup.

**Implementation and preservation contract.** Retain float shapes and zero-output/base behavior; calculator result is not a stock or journal receipt.

**Acceptance and floor.** Overhead15000 on base5000 gives3; base zero guard; cost250 at20 percent price300.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-098-CALCULATIONS-COVERAGE.md).


## Absorption legacy behavior and qualified evidence

### Ownership

This file owns the absorption interface compatibility and its qualified result evidence in this module. The pinned source anchor is `rust/crates/calculations/cost_accounting/src/absorption.rs`, line 35. Preserve its existing compatibility behavior.

### Does not own

This file does not own other crates’ authoritative state, external execution or universal rollout approval.

### Invariants

Preserve pinned observable compatibility. product_cost sums direct materials labor and expenses then manufacturing overhead; overhead_absorption divides by positive base; cost_plus_pricing applies percent markup. Keep provenance and qualified result state explicit.

### Integration

~~~text
Scoped owner inputs and pinned module behavior
   ↓
Absorption legacy behavior and qualified evidence
   ↓
Absorption result reader and synthetic compatibility harness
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

**Proposed; NotRun.** Overhead15000 on base5000 gives3; base zero guard; cost250 at20 percent price300. Verify legacy compatibility separately and do not report an effect absent owner evidence.
