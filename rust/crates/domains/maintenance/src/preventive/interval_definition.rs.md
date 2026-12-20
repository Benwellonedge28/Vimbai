<!-- Interval Definition completeness evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed `preventive::interval_definition` maintenance boundary, with implementation planned at `src/preventive/interval_definition.rs`. The pinned owner design declares `src/preventive/interval_definition.rs` at line 1070.

# Does not own

This file does not own equipment control, physical work procedures, stock custody, personnel authority, costing arithmetic, settlement, or ledger posting. Use qualified owner evidence for independently governed effects.

# Invariants

Record calendar, usage or combined basis with anchor and signed rule revision. Do not reset recurrence from submission or unqualified completion.

# Integration

~~~text
qualified usage observations and approved service rules
   ↓
Interval Definition completeness evidence
   ↓
Maintenance due assessment and proposed job
~~~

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

**Proposed; NotRun.** NotRun. Usage and calendar triggers identify the same planned service. Create one qualifying recurrence. A logged work draft does not reset its meter/calendar anchor; only separately accepted service does. For this typed boundary: Compare a complete local synthetic observation with a second observation missing its required owner basis. Keep the original observed values for `scoped_object`, `observation_cut`, `unit` distinct from the unqualified observation; do not flatten the difference to one success/default. Use a local synthetic fixture; observe no source writes.
