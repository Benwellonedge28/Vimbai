# Ownership

This file owns the proposed `corrective::mod` maintenance boundary, with implementation planned at `src/corrective/mod.rs`.

Exact repository placement verified against [pinned master](../../MAINTENANCE-DESIGN.md) line 1096 for `rust/crates/domains/maintenance/src/corrective/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own equipment control, physical work procedures, stock custody, personnel authority, costing arithmetic, settlement, or ledger posting. Use qualified owner evidence for independently governed effects.

# Invariants

Package corrective service scope and review references rather than repair instructions. No completed task or plan label can qualify independent safety or return-to-service evidence.

Reconciliation rule: Expose ordinary office-service defect, repair report and restoration review references without describing physical work or performing changes.

Exact direct planned child contracts: `corrective_requirement.rs.md`, `defect_reference.rs.md`, `failure_reference.rs.md`, `permanent_repair.rs.md`, `recurrence_review.rs.md`, `repair_scope.rs.md`, `repair_verification.rs.md`, `restoration_requirement.rs.md`, `temporary_repair.rs.md`.

# Integration

```text
qualified finding and approved decision owner
   ↓
corrective::mod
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

File-specific proposed acceptance (NotRun): Reader shows ordinary copier repair reported, but restoration verification unresolved; it cannot merge the two status labels.

Case trace: [s08](../../MAINTENANCE-FOUNDATION-AND-PLANNING-ACCEPTANCE-120.md#s08).

See [S08](../../MAINTENANCE-FOUNDATION-AND-PLANNING-ACCEPTANCE-120.md#s08). **NotRun.** Exercise the invariant with matching evidence, then stale or missing evidence, and retry using the original input identity. No stock, money, safety or other owner effect may follow by inference.
