<!-- Deterioration History completeness evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed `predictive::deterioration_history` maintenance boundary, with implementation planned at `src/predictive/deterioration_history.rs`. The pinned owner design declares `src/predictive/deterioration_history.rs` at line 1115.

# Does not own

This file does not own equipment control, physical work procedures, stock custody, personnel authority, costing arithmetic, settlement, or ledger posting. Use qualified owner evidence for independently governed effects.

# Invariants

Pin comparable series and retain corrections separate from new measurements. Advisory output cannot grant protected authority or certify condition.

# Integration

~~~text
verified observations, inspections and model evidence
   ↓
Deterioration History completeness evidence
   ↓
Maintenance condition/forecast and review
~~~

# Scalability

No semantic limit is imposed on eligible maintenance objects or evidence. Admit bounded operations, stream/paginate stable results and preserve resumable progress; never equate partial processing with full coverage.

# Determinism

Pin calendar, governing rules, observed source and scope editions. Tie-break using stable IDs or committed sequence rather than arrival or wall-clock timing. Preserve original intent identity on retry.

# Resource safety

Use safe Rust. Bound temporary resources, release admission on cancellation, and retain needed original evidence identifiers. Do not hold a transaction across independent owner calls or expose protected contents in diagnostics.

# Errors

Distinguish MeasurementUnavailable / IncomparableInput. Treat absent, rejected and unknown outcomes distinctly; recover indeterminate writes by original identity.

# Serialization

Use versioned typed form with `object_id, configuration_edition, source_cut, unit, evidence_ref`. Preserve exact numeric unit and presence, immutable revision and verification state; reject unsupported controlling values before mutation.

# Testing

**Proposed; NotRun.** NotRun. A stale observation exceeds a bound while a forecast indicates an issue. Report stale/unqualified input and advisory forecast; neither alone confirms a defect or authorizes work. For this typed boundary: Compare a complete local synthetic observation with a second observation missing its required owner basis. Keep the original observed values for `configuration_edition`, `source_cut`, `unit` distinct from the unqualified observation; do not flatten the difference to one success/default. Use a local synthetic fixture; observe no source writes.
