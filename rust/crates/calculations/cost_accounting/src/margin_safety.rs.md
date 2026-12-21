# Margin-of-safety models

Pinned source: [rust/crates/calculations/cost_accounting/src/margin_safety.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/cost_accounting/src/margin_safety.rs). Git blob `f37e4ee41b2bfecb0de6d326f8566f9f7f10e507`.

**Observed at the pin.** margin_of_safety subtracts break-even amounts guarding nonpositive denominators; margin_from_basic_data derives break-even from positive contribution; sales_for_target_mos returns infinity at targets100% or more.

**Implementation and preservation contract.** Preserve inclusive risk thresholds and existing numeric surface; define nonfinite wire handling independently and never report modeled sales as actual.

**Acceptance and floor.** Current100 vs break-even80 low, vs90 medium; nonpositive contribution fallback and target100 infinity on numeric interface.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-098-CALCULATIONS-COVERAGE.md).


## Margin safety legacy behavior and qualified evidence

### Ownership

This file owns the margin safety interface compatibility and its qualified result evidence in this module. The pinned source anchor is `rust/crates/calculations/cost_accounting/src/margin_safety.rs`, line 37. Preserve its existing compatibility behavior.

### Does not own

This file does not own other crates’ authoritative state, external execution or universal rollout approval.

### Invariants

Preserve pinned observable compatibility. margin_of_safety subtracts break-even amounts guarding nonpositive denominators; margin_from_basic_data derives break-even from positive contribution; sales_for_target_mos returns infinity at targets100% or more. Keep provenance and qualified result state explicit.

### Integration

~~~text
Scoped owner inputs and pinned module behavior
   ↓
Margin safety legacy behavior and qualified evidence
   ↓
Margin safety result reader and synthetic compatibility harness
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

**Proposed; NotRun.** Current100 vs break-even80 low, vs90 medium; nonpositive contribution fallback and target100 infinity on numeric interface. Verify legacy compatibility separately and do not report an effect absent owner evidence.
