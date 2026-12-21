# Ownership

This file owns the proposed `deferred::mod` maintenance boundary, with implementation planned at `src/deferred/mod.rs`.

Exact owning design pin: [rust/crates/domains/maintenance/MAINTENANCE-DESIGN.md:1228](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/maintenance/MAINTENANCE-DESIGN.md#L1228).

# Does not own

This file does not own equipment control, physical work procedures, stock custody, personnel authority, costing arithmetic, settlement, or ledger posting. Use qualified owner evidence for independently governed effects.

# Invariants

Expose controlled deferral records; risk and service permission remain separately governed. No completed task or plan label can qualify independent safety or return-to-service evidence.

**File-specific invariant:** Expose ordinary office service deferral administrative record, externally reviewed restriction and independent disposition metadata; no approval or physical control follows. Direct owner-local child contracts: `deferral_authority.rs.md`, `deferral_expiry.rs.md`, `deferral_reason.rs.md`, `deferral_request.rs.md`, `operating_restriction.rs.md`, `overdue_deferral.rs.md`, `review_requirement.rs.md`, `risk_assessment_reference.rs.md`, `temporary_control.rs.md`, `verification.rs.md`.

# Integration

```text
qualified finding and approved decision owner
   ↓
deferred::mod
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

**File-specific proposed acceptance (NotRun):** A proposed desk maintenance deferral has note D and missing independent acceptance receipt. Reader shows proposed, review unknown, schedule unchanged.

Original acceptance trace: `rust/crates/domains/maintenance/MAINTENANCE-FOUNDATION-AND-PLANNING-ACCEPTANCE-120.md#s08`. This is design qualification only; execution and owner acceptance remain NotRun.
