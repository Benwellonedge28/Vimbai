# Ownership

This file owns the proposed `meters::mod` maintenance boundary, with implementation planned at `src/meters/mod.rs`.

Exact planned location: [pinned master](../../MAINTENANCE-DESIGN.md) line 747; design only, not implementation or execution evidence.

# Does not own

This file does not own equipment control, physical work procedures, stock custody, personnel authority, costing arithmetic, settlement, or ledger posting. Use qualified owner evidence for independently governed effects.

# Invariants

Expose typed meter identities and qualified readings without assuming resets or filling missing samples. Do not reset recurrence from submission or unqualified completion.

Reconciliation rule: Meter facade composes recorded observations and source references, distinct from plans, proposed interpretation or completed service evidence. Exact direct child contracts: `cumulative_usage.rs`, `cycles.rs`, `distance.rs`, `energy_usage.rs`, `meter_definition.rs`, `meter_identity.rs`, `meter_reading.rs`, `meter_replacement.rs`, `meter_reset.rs`, `meter_rollover.rs`, `operating_hours.rs`, `production_usage.rs`, `reading_correction.rs`, `reading_quality.rs`, `reading_source.rs`, `starts.rs`, `validation.rs`.

# Integration

```text
qualified usage observations and approved service rules
   ↓
meters::mod
   ↓
Maintenance due assessment and proposed job
```

Resolve exact Book/object scope, operative evidence and reviewed edition before publishing or changing state.

# Scalability

No semantic limit is imposed on eligible maintenance objects or evidence. Admit bounded operations, stream/paginate stable results and preserve resumable progress; never equate partial processing with full coverage.

# Determinism

Pin calendar, governing rules, observed source and scope editions. Tie-break using stable IDs or committed sequence rather than arrival or wall-clock timing. Preserve original intent identity on retry.

# Resource safety

Use safe Rust. Bound temporary resources, release admission on cancellation, and retain needed original evidence identifiers. Do not hold a transaction across independent owner calls or expose protected contents in diagnostics.

# Errors

Distinguish ReadingStale / DueUnresolved. Treat absent, rejected and unknown outcomes distinctly; recover indeterminate writes by original identity.

# Serialization

Use versioned typed form with `meter_id, scoped_object, observation_cut, unit, recurrence_edition`. Preserve exact numeric unit and presence, immutable revision and verification state; reject unsupported controlling values before mutation.

# Testing

File-specific proposed acceptance (NotRun): Two generic meter records report 10 and 12 units with distinct timestamps; both observed values retained, no service triggered.

See [S06](../../MAINTENANCE-FOUNDATION-AND-PLANNING-ACCEPTANCE-120.md#s06). **NotRun.** Exercise the invariant with matching evidence, then stale or missing evidence, and retry using the original input identity. No stock, money, safety or other owner effect may follow by inference.
