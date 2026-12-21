<!-- Interval evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed `preventive::calendar_based::interval` maintenance boundary, with implementation planned at `src/preventive/calendar_based/interval.rs`. The pinned owner design declares `src/preventive/calendar_based/interval.rs` at line 1073.

# Does not own

This file does not own equipment control, physical work procedures, stock custody, personnel authority, costing arithmetic, settlement, or ledger posting. Use qualified owner evidence for independently governed effects.

# Invariants

Persist recurrence basis and timezone; retain overdue occurrence when rule changes. Do not reset recurrence from submission or unqualified completion.

# Integration

~~~text
qualified usage observations and approved service rules
   ↓
Interval evidence boundary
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

**Proposed; NotRun.** **NotRun.** Usage and calendar triggers identify the same planned service. Create one qualifying recurrence. A logged work draft does not reset its meter/calendar anchor; only separately accepted service does. At the interval boundary, make the original observation incomplete while retaining the prior qualified record. Verify: Persist recurrence basis and timezone; retain overdue occurrence when rule changes. Compare source result, not an inferred write.
