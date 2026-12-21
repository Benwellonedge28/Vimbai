# Ownership

This file owns the proposed `autonomous::mod` maintenance boundary, with implementation planned at `src/autonomous/mod.rs`.

Exact owning design pin: [rust/crates/domains/maintenance/MAINTENANCE-DESIGN.md:1177](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/maintenance/MAINTENANCE-DESIGN.md#L1177).

# Does not own

This file does not own equipment control, physical work procedures, stock custody, personnel authority, costing arithmetic, settlement, or ledger posting. Use qualified owner evidence for independently governed effects.

# Invariants

Expose human operator eligibility and evidence, not autonomous machine control. No completed task or plan label can qualify independent safety or return-to-service evidence.

**File-specific invariant:** Compose ordinary office facilities administrative work-note review references and separately reported completion evidence; no autonomous machine or personnel action. Direct owner-local child contracts: `authorised_minor_service.rs.md`, `escalation_requirement.rs.md`, `operator_checklist.rs.md`, `operator_competence_reference.rs.md`, `operator_task.rs.md`, `routine_cleaning.rs.md`, `routine_inspection.rs.md`, `routine_lubrication.rs.md`, `verification.rs.md`.

# Integration

```text
qualified finding and approved decision owner
   ↓
autonomous::mod
   ↓
Maintenance planned-work and eligibility reviewers
```

Resolve exact Book/object scope, operative evidence and reviewed edition before publishing or changing state.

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

See [S08](../../MAINTENANCE-FOUNDATION-AND-PLANNING-ACCEPTANCE-120.md#s08). **NotRun.** Exercise the invariant with matching evidence, then stale or missing evidence, and retry using the original input identity. No stock, money, safety or other owner effect may follow by inference.

**File-specific proposed acceptance (NotRun):** Facade reads reported minor service note and missing independent acceptance record. Reader shows reported work only and no authority or physical action.

Original acceptance trace: `rust/crates/domains/maintenance/MAINTENANCE-FOUNDATION-AND-PLANNING-ACCEPTANCE-120.md#s08`. This is design qualification only; execution and owner acceptance remain NotRun.
