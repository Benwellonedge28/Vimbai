<!-- Operator Competence Reference evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed `autonomous::operator_competence_reference` maintenance boundary, with implementation planned at `src/autonomous/operator_competence_reference.rs`. The pinned owner design declares `src/autonomous/operator_competence_reference.rs` at line 1184.

# Does not own

This file does not own equipment control, physical work procedures, stock custody, personnel authority, costing arithmetic, settlement, or ledger posting. Use qualified owner evidence for independently governed effects.

# Invariants

Verify qualified operator and task class within effective period. No completed task or plan label can qualify independent safety or return-to-service evidence.

# Integration

~~~text
qualified finding and approved decision owner
   ↓
Operator Competence Reference evidence boundary
   ↓
Maintenance planned-work and eligibility reviewers
~~~

# Scalability

No semantic limit is imposed on eligible maintenance objects or evidence. Admit bounded operations, stream/paginate stable results and preserve resumable progress; never equate partial processing with full coverage.

# Determinism

Pin calendar, governing rules, observed source and scope editions. Tie-break using stable IDs or committed sequence rather than arrival or wall-clock timing. Preserve original intent identity on retry.

# Resource safety

Use safe Rust. Bound temporary resources, release admission on cancellation, and retain needed original evidence identifiers. Do not hold a transaction across independent owner calls or expose protected contents in diagnostics.

# Errors

Distinguish DeferralExpired / VerificationPending. Treat absent, rejected and unknown outcomes distinctly; recover indeterminate writes by original identity.

# Serialization

Use versioned typed form with `operation_id, defect_ref, restriction_ref, authority_edition, expiry`. Preserve exact numeric unit and presence, immutable revision and verification state; reject unsupported controlling values before mutation.

# Testing

**Proposed; NotRun.** **NotRun.** Temporary repair recorded and deferral is now expired. Preserve the performed repair, flag restriction/review status and do not return the equipment to service without qualified authority. At the operator competence reference boundary, make the original observation incomplete while retaining the prior qualified record. Verify: No completed task or plan label can qualify independent safety or return-to-service evidence. Compare source result, not an inferred write.
