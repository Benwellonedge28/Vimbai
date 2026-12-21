<!-- Procedure Document Reference evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed `task_library::procedure_document_reference` maintenance boundary, with implementation planned at `src/task_library/procedure_document_reference.rs`. The pinned owner design declares `src/task_library/procedure_document_reference.rs` at line 1290.

# Does not own

This file does not own equipment control, physical work procedures, stock custody, personnel authority, costing arithmetic, settlement, or ledger posting. Use qualified owner evidence for independently governed effects.

# Invariants

Use exact authorized Documents edition and verify applicability before use. Planning never creates a work authorization or completed task.

# Integration

~~~text
competent rules and qualified planning sources
   ↓
Procedure Document Reference evidence boundary
   ↓
Maintenance proposed plan and governed task intake
~~~

# Scalability

No semantic limit is imposed on eligible maintenance objects or evidence. Admit bounded operations, stream/paginate stable results and preserve resumable progress; never equate partial processing with full coverage.

# Determinism

Pin calendar, governing rules, observed source and scope editions. Tie-break using stable IDs or committed sequence rather than arrival or wall-clock timing. Preserve original intent identity on retry.

# Resource safety

Use safe Rust. Bound temporary resources, release admission on cancellation, and retain needed original evidence identifiers. Do not hold a transaction across independent owner calls or expose protected contents in diagnostics.

# Errors

Distinguish PlanUnqualified / RequirementMissing. Treat absent, rejected and unknown outcomes distinctly; recover indeterminate writes by original identity.

# Serialization

Use versioned typed form with `plan_or_task_id, edition, scope, prerequisites, competent_source_ref`. Preserve exact numeric unit and presence, immutable revision and verification state; reject unsupported controlling values before mutation.

# Testing

**Proposed; NotRun.** **NotRun.** A formerly approved task is superseded while an older approved plan still references it. Retain and audit the older edition; require explicit applicability and approval before rolling the new task into active work. At the procedure document reference boundary, make the original observation incomplete while retaining the prior qualified record. Verify: Use exact authorized Documents edition and verify applicability before use. Compare source result, not an inferred write.
