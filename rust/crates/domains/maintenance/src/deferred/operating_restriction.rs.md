# Ownership

This file owns the proposed `deferred::operating_restriction` maintenance boundary, with implementation planned at `src/deferred/operating_restriction.rs`.

Exact owning design pin: [rust/crates/domains/maintenance/MAINTENANCE-DESIGN.md:1232](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/maintenance/MAINTENANCE-DESIGN.md#L1232).

# Does not own

This file does not own equipment control, physical work procedures, stock custody, personnel authority, costing arithmetic, settlement, or ledger posting. Use qualified owner evidence for independently governed effects.

# Invariants

Bind qualified restrictions and responsible owner; absence doesn't imply safe operation. No completed task or plan label can qualify independent safety or return-to-service evidence.

**File-specific invariant:** An externally issued office furniture maintenance schedule restriction-reference document is recorded by exact edition and review status only, not physical settings or operating guidance.

# Integration

```text
qualified finding and approved decision owner
   ↓
deferred::operating_restriction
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

**File-specific proposed acceptance (NotRun):** Fictional service calendar W has external restriction note R@1; later R@2 pending. Reader preserves R@1 history and R@2 unresolved, no action.

Original acceptance trace: `rust/crates/domains/maintenance/MAINTENANCE-FOUNDATION-AND-PLANNING-ACCEPTANCE-120.md#s08`. This is design qualification only; execution and owner acceptance remain NotRun.
