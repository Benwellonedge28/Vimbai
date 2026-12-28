# Material variance and rounding

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Addresses `material-variance-analyze` and `material-variance-several`, new on 2026-12-27.

| Rule | Where it is tested |
| --- | --- |
| The part from the price and the part from the use come to the whole | `a_dearer_price_and_more_used` |
| Several materials; one without a name is `Unknown`, and no difference is `None` | `several_materials_together` |

One cost against another is answered at `standard-cost-variance-analysis`.

Pinned source: [rust/crates/calculations/cost_accounting/src/material_variance.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/cost_accounting/src/material_variance.rs). Git blob `60fe2562d52c9ca3d66cb11f2c756fabffee7c94`.

**Observed at the pin.** Uses standard minus actual; price uses actual quantity and usage uses standard price; total_check rounds sum of unrounded parts. Simple and full APIs label zero differently.

**Implementation and preservation contract.** Preserve shared py_round2 and zero labels, blank batch names and raw vs rounded fields; not usage or stock proof.

**Acceptance and floor.** SP5 AP6 SQ10 AQ12 gives −12 price, −10 usage, −22 total; exact equality and blank batch key cases.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-098-CALCULATIONS-COVERAGE.md).


## Material variance legacy behavior and qualified evidence

### Ownership

This file owns the material variance interface compatibility and its qualified result evidence in this module. The pinned source anchor is `rust/crates/calculations/cost_accounting/src/material_variance.rs`, line 42. Preserve its existing compatibility behavior.

### Does not own

This file does not own other crates’ authoritative state, external execution or universal rollout approval.

### Invariants

Preserve pinned observable compatibility. Uses standard minus actual; price uses actual quantity and usage uses standard price; total_check rounds sum of unrounded parts. Simple and full APIs label zero differently. Keep provenance and qualified result state explicit.

### Integration

~~~text
Scoped owner inputs and pinned module behavior
   ↓
Material variance legacy behavior and qualified evidence
   ↓
Material variance result reader and synthetic compatibility harness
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

**Proposed; NotRun.** SP5 AP6 SQ10 AQ12 gives −12 price, −10 usage, −22 total; exact equality and blank batch key cases. Verify legacy compatibility separately and do not report an effect absent owner evidence.
