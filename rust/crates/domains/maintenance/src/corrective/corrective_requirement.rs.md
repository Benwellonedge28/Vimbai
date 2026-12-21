# Ownership

This file owns the proposed `corrective::corrective_requirement` maintenance boundary, with implementation planned at `src/corrective/corrective_requirement.rs`.

Exact repository placement verified against pinned master line 1097; planned design only, not implementation evidence.

# Does not own

This file does not own equipment control, physical work procedures, stock custody, personnel authority, costing arithmetic, settlement, or ledger posting. Use qualified owner evidence for independently governed effects.

# Invariants

Bind verified defect or failure, responsible owner and intended remediation criteria. No completed task or plan label can qualify independent safety or return-to-service evidence.

Reconciliation rule: Preserve the cited externally approved office equipment repair requirement and version, not a repair method.

# Integration

```text
qualified finding and approved decision owner
   ↓
corrective::corrective_requirement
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

File-specific proposed acceptance (NotRun): Printer repair request references requirement A; updated B is not silently applied to the older work order.

See [S08](../../MAINTENANCE-FOUNDATION-AND-PLANNING-ACCEPTANCE-120.md#s08). **NotRun.** Exercise the invariant with matching evidence, then stale or missing evidence, and retry using the original input identity. No stock, money, safety or other owner effect may follow by inference.
