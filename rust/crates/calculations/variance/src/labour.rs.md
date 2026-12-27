# Labour variance sign by endpoint

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

What labour cost against the plan, split into the rate and the hours. Exact decimals; amounts are answered as text with two decimal places. Hours keep every place. Since 2026-12-27 it answers at `labour-variance-analyze` and `labour-variance-departments`.

| Rule | Where it is tested |
| --- | --- |
| Paying more than the planned rate is a loss | `rate_variance_matches_python_service` |
| Without planned hours, they are worked out from the output | `efficiency_variance_uses_expected_hours_when_standard_is_zero` |
| For a department, the planned hours follow what it really made | `department_analysis_flexes_standard_hours` |

Pinned source: [rust/crates/calculations/variance/src/labour.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/variance/src/labour.rs). Git blob `1d1ce6474f7995b15d4bb94c9df31e0dadca8d15`.

**Observed at the pin.** labour_variance rate=(SR−AR)×AH and efficiency=(SH−AH)×SR; zero standard hours substitutes actual output×hours per unit; idle negative. Department labour uses opposite cost sign.

**Implementation and preservation contract.** Keep route-specific signs and flex rule, no payroll/time ledger writes; qualified data provenance stays external.

**Acceptance and floor.** SR10 AR12 AH5 rate−10 in variance main and +10 in department convention; include zero SH and idle-hour checks.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-096-CALCULATIONS-COVERAGE.md).


## Labour legacy behavior and qualified evidence

### Ownership

This file owns the labour interface compatibility and its qualified result evidence in this module. The pinned source anchor is `rust/crates/calculations/variance/src/labour.rs`, line 56. Preserve its existing compatibility behavior.

### Does not own

This file does not own other crates’ authoritative state, external execution or universal rollout approval.

### Invariants

Preserve pinned observable compatibility. labour_variance rate=(SR−AR)×AH and efficiency=(SH−AH)×SR; zero standard hours substitutes actual output×hours per unit; idle negative. Department labour uses opposite cost sign. Keep provenance and qualified result state explicit.

### Integration

~~~text
Scoped owner inputs and pinned module behavior
   ↓
Labour legacy behavior and qualified evidence
   ↓
Labour result reader and synthetic compatibility harness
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

**Proposed; NotRun.** SR10 AR12 AH5 rate−10 in variance main and +10 in department convention; include zero SH and idle-hour checks. Verify legacy compatibility separately and do not report an effect absent owner evidence.
