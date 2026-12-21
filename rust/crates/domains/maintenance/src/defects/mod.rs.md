# Ownership

This file owns the proposed `defects::mod` maintenance boundary, with implementation planned at `src/defects/mod.rs`.

Exact planned location: [pinned master](../../MAINTENANCE-DESIGN.md) line 892; design only, not implementation or execution evidence.

# Does not own

This file does not own equipment control, physical work procedures, stock custody, personnel authority, costing arithmetic, settlement, or ledger posting. Use qualified owner evidence for independently governed effects.

# Invariants

Expose evidence-backed defect registration and diagnosis separately from incident response execution. Advisory output cannot grant protected authority or certify condition.

Reconciliation rule: Defect record closure and independent closure evidence are separate documentary states. Exact direct child contracts: `corrective_requirement.rs`, `defect.rs`, `defect_assessment.rs`, `defect_evidence.rs`, `defect_identity.rs`, `defect_location.rs`, `defect_priority.rs`, `defect_report.rs`, `defect_resolution.rs`, `defect_severity.rs`, `recurrence.rs`, `temporary_control_reference.rs`, `verification.rs`.

# Integration

```text
verified observations, inspections and model evidence
   ↓
defects::mod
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

File-specific proposed acceptance (NotRun): D1 reported closed lacks receipt, D2 closure evidenced; show each status individually.

See [S07](../../MAINTENANCE-FOUNDATION-AND-PLANNING-ACCEPTANCE-120.md#s07). **NotRun.** Exercise the invariant with matching evidence, then stale or missing evidence, and retry using the original input identity. No stock, money, safety or other owner effect may follow by inference.
