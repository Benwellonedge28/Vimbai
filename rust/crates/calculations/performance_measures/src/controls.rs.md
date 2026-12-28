# Control exception scoring

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Marks for how often a control failed when it was tested. The rates are exact decimals; percentages are answered as text with one decimal place.

| Rule | Where it is tested |
| --- | --- |
| No failures is good, up to 5% is a deficiency, up to 10% is significant, above that is a material weakness | `deficiency_bands_are_inclusive_at_the_boundaries` |
| A control that was never tested counts as good | `deficiency_bands_are_inclusive_at_the_boundaries` |

Pinned source: [rust/crates/calculations/performance_measures/src/controls.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/performance_measures/src/controls.rs). Git blob `9b8b12ca990680945fbcf30bfbac3776e6632fb8`.

**Observed at the pin.** test computes exception rate per Control; zero maps None, up to 5 percent Deficiency, up to 10 percent Significant, above Material; rates rendered as rounded percent. Zero sample has legacy fallback.

**Implementation and preservation contract.** Preserve band inclusivity, stable names and sample-size behavior on existing interface. New qualified audit interface must distinguish no sample from verified absence of exceptions; no assurance opinion.

**Acceptance and floor.** Check 0/20, 1/20, 2/20, 3/20 and zero sample; bands and emitted labels stay distinct.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-096-CALCULATIONS-COVERAGE.md).


## Controls legacy behavior and qualified evidence

### Ownership

This file owns the controls interface compatibility and its qualified result evidence in this module. The pinned source anchor is `rust/crates/calculations/performance_measures/src/controls.rs`, line 18. Preserve its existing compatibility behavior.

### Does not own

This file does not own other crates’ authoritative state, external execution or universal rollout approval.

### Invariants

Preserve pinned observable compatibility. test computes exception rate per Control; zero maps None, up to 5 percent Deficiency, up to 10 percent Significant, above Material; rates rendered as rounded percent. Zero sample has legacy fallback. Keep provenance and qualified result state explicit.

### Integration

~~~text
Scoped owner inputs and pinned module behavior
   ↓
Controls legacy behavior and qualified evidence
   ↓
Controls result reader and synthetic compatibility harness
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

**Proposed; NotRun.** Check 0/20, 1/20, 2/20, 3/20 and zero sample; bands and emitted labels stay distinct. Verify legacy compatibility separately and do not report an effect absent owner evidence.
