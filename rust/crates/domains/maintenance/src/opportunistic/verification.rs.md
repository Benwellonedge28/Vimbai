<!-- Maintenance verification contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed `opportunistic::verification` maintenance boundary, with implementation planned at `src/opportunistic/verification.rs`.

# Does not own

This file does not own equipment control, physical work procedures, stock custody, personnel authority, costing arithmetic, settlement, or ledger posting. Use qualified owner evidence for independently governed effects; no live dispatch, equipment or vehicle control, hazardous procedures or financial effect.

# Invariants

Check clash, capacity and approvals; do not implicitly include work under another permit. No completed task or plan label can qualify independent safety or return-to-service evidence.

# Integration

~~~text
qualified finding and approved decision owner
   ↓
Maintenance verification contract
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

**Proposed; NotRun.** Temporary repair recorded and deferral is now expired. Preserve the performed repair, flag restriction/review status and do not return the equipment to service without qualified authority. Verify the verification result tracks its own scoped evidence; an unavailable owner result stays unresolved.
