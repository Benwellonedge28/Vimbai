<!-- Permit Requirements evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed `job_planning::permit_requirements` maintenance boundary, with implementation planned at `src/job_planning/permit_requirements.rs`. The pinned owner design declares `src/job_planning/permit_requirements.rs` at line 1463.

# Does not own

This file does not own equipment control, physical work procedures, stock custody, personnel authority, costing arithmetic, settlement, or ledger posting. Use qualified owner evidence for independently governed effects.

# Invariants

Use competent permit reference and applicability; requirement match is not approval. Use explicit proposal, confirmed reservation, authorized work and execution states.

# Integration

~~~text
verified Maintenance need and provider availability
   ↓
Permit Requirements evidence boundary
   ↓
Maintenance approved scheduling or work-order interface
~~~

# Scalability

No semantic limit is imposed on eligible maintenance objects or evidence. Admit bounded operations, stream/paginate stable results and preserve resumable progress; never equate partial processing with full coverage.

# Determinism

Pin calendar, governing rules, observed source and scope editions. Tie-break using stable IDs or committed sequence rather than arrival or wall-clock timing. Preserve original intent identity on retry.

# Resource safety

Use safe Rust. Bound temporary resources, release admission on cancellation, and retain needed original evidence identifiers. Do not hold a transaction across independent owner calls or expose protected contents in diagnostics.

# Errors

Distinguish CapacityConflict / OutcomeUnknown. Treat absent, rejected and unknown outcomes distinctly; recover indeterminate writes by original identity.

# Serialization

Use versioned typed form with `operation_id, work_scope, revision, interval, reservation_ref`. Preserve exact numeric unit and presence, immutable revision and verification state; reject unsupported controlling values before mutation.

# Testing

**Proposed; NotRun.** **NotRun.** One provider slot and two overlapping candidate jobs. Confirm at most one qualified reservation. If the linked costing call returns only a cost-entry reference without an updated summary, preserve unknown summary and resolve the original charge without duplicating it. At the permit requirements boundary, make the original observation incomplete while retaining the prior qualified record. Verify: Use competent permit reference and applicability; requirement match is not approval. Compare source result, not an inferred write.
