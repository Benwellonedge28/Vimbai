# Single-factor allocation estimate

Pinned source: [rust/crates/calculations/cost_accounting/src/limiting_factor.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/cost_accounting/src/limiting_factor.rs). Git blob `1db5f017d0d8f5f31ce8d48aa7bf0d4841f6b9d7`.

**Observed at the pin.** analyze_limiting_factor ranks contribution per positive factor and caps by remaining capacity over factor and demand; nonpositive factor takes demand.

**Implementation and preservation contract.** Keep legacy arithmetic and require separately qualified inputs for an operational plan. No reservation/production effect.

**Acceptance and floor.** Capacity10 factor2 demand10 yields5 if ranked first; zero-factor case separately and equal rank input order.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-098-CALCULATIONS-COVERAGE.md).


## Limiting factor legacy behavior and qualified evidence

### Ownership

This file owns the limiting factor interface compatibility and its qualified result evidence in this module. The pinned source anchor is `rust/crates/calculations/cost_accounting/src/limiting_factor.rs`, line 42. Preserve its existing compatibility behavior.

### Does not own

This file does not own other crates’ authoritative state, external execution or universal rollout approval.

### Invariants

Preserve pinned observable compatibility. analyze_limiting_factor ranks contribution per positive factor and caps by remaining capacity over factor and demand; nonpositive factor takes demand. Keep provenance and qualified result state explicit.

### Integration

~~~text
Scoped owner inputs and pinned module behavior
   ↓
Limiting factor legacy behavior and qualified evidence
   ↓
Limiting factor result reader and synthetic compatibility harness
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

**Proposed; NotRun.** Capacity10 factor2 demand10 yields5 if ranked first; zero-factor case separately and equal rank input order. Verify legacy compatibility separately and do not report an effect absent owner evidence.
