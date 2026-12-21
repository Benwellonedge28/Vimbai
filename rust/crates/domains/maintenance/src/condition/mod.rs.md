# Ownership

This file owns the proposed `condition::mod` maintenance boundary, with implementation planned at `src/condition/mod.rs`.

Exact planned location: [pinned master](../../MAINTENANCE-DESIGN.md) line 725; design only, not implementation or execution evidence.

# Does not own

This file does not own equipment control, physical work procedures, stock custody, personnel authority, costing arithmetic, settlement, or ledger posting. Use qualified owner evidence for independently governed effects.

# Invariants

Expose condition observations and qualified assessments separately without inferring failure. Advisory output cannot grant protected authority or certify condition.

Reconciliation rule: A condition assessment observation retains measured and missing input references, independently of any later review. Exact direct child contracts: `condition_assessment.rs`, `condition_history.rs`, `condition_indicator.rs`, `condition_observation.rs`, `deterioration_evidence.rs`, `operating_baseline.rs`, `stale_observation.rs`, `threshold_reference.rs`, `trend_evidence.rs`, `uncertainty.rs`, `verification.rs`.

# Integration

```text
verified observations, inspections and model evidence
   ↓
condition::mod
   ↓
Maintenance condition/forecast and review
```

Resolve exact Book/object scope, operative evidence and reviewed edition before publishing or changing state.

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

File-specific proposed acceptance (NotRun): Condition records C1 observed and C2 no reading are returned separately; C2 is not treated as normal.

See [S07](../../MAINTENANCE-FOUNDATION-AND-PLANNING-ACCEPTANCE-120.md#s07). **NotRun.** Exercise the invariant with matching evidence, then stale or missing evidence, and retry using the original input identity. No stock, money, safety or other owner effect may follow by inference.
