# Divestiture estimate and retained interest

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

| Rule | Where it is tested |
| --- | --- |
| The price and the carrying value are needed, and the value of a part that is kept. Costs and goodwill may be left out. Until 2026-12-27 a missing price was nothing, which made the sale a loss | `a_sale_without_its_price_is_refused_and_not_a_loss` |

Pinned source: [rust/crates/calculations/group_accounting/src/divestiture.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/group_accounting/src/divestiture.rs). Git blob `a18593b54ffcfd17229055ae062825c8f0015641`.

**Observed at the pin.** evaluate integrates net proceeds, carrying net of goodwill and retained fair value; still derecognizes full carrying value on retained-interest branch.

**Implementation and preservation contract.** Preserve compatibility estimates but detect known unbalanced suggested legs and bar them from Ledger owner path.

**Acceptance and floor.** Proceeds120 costs10 carrying100 goodwill5 gives gain15; retained fair value20 adds modeled20, separately reject unbalanced proposal.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-097-CALCULATIONS-COVERAGE.md).


## Divestiture legacy behavior and qualified evidence

### Ownership

This file owns the divestiture interface compatibility and its qualified result evidence in this module. The pinned source anchor is `rust/crates/calculations/group_accounting/src/divestiture.rs`, line 31. Preserve its existing compatibility behavior.

### Does not own

This file does not own other crates’ authoritative state, external execution or universal rollout approval.

### Invariants

Preserve pinned observable compatibility. evaluate integrates net proceeds, carrying net of goodwill and retained fair value; still derecognizes full carrying value on retained-interest branch. Keep provenance and qualified result state explicit.

### Integration

~~~text
Scoped owner inputs and pinned module behavior
   ↓
Divestiture legacy behavior and qualified evidence
   ↓
Divestiture result reader and synthetic compatibility harness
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

**Proposed; NotRun.** Proceeds120 costs10 carrying100 goodwill5 gives gain15; retained fair value20 adds modeled20, separately reject unbalanced proposal. Verify legacy compatibility separately and do not report an effect absent owner evidence.
