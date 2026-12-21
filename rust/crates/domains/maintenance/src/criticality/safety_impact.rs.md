# Ownership

This file owns the proposed `criticality::safety_impact` maintenance boundary, with implementation planned at `src/criticality/safety_impact.rs`.

Exact owning design pin: [rust/crates/domains/maintenance/MAINTENANCE-DESIGN.md:707](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/maintenance/MAINTENANCE-DESIGN.md#L707).

# Does not own

This file does not own equipment control, physical work procedures, stock custody, personnel authority, costing arithmetic, settlement, or ledger posting. Use qualified owner evidence for independently governed effects.

# Invariants

Reference competent safety assessment only and mark unknown explicitly. Use effective-dated context, not presentation names or out-of-date classifications.

**File-specific invariant:** An external ordinary office facilities review-document pointer and current edition are metadata only, not an independent safety-impact evaluation or operational permission.

# Integration

```text
verified site context and governing classification evidence
   ↓
criticality::safety_impact
   ↓
Maintenance scope and prioritisation qualifiers
```

Resolve exact Book/object scope, operative evidence and reviewed edition before publishing or changing state.

# Scalability

No semantic limit is imposed on eligible maintenance objects or evidence. Admit bounded operations, stream/paginate stable results and preserve resumable progress; never equate partial processing with full coverage.

# Determinism

Pin calendar, governing rules, observed source and scope editions. Tie-break using stable IDs or committed sequence rather than arrival or wall-clock timing. Preserve original intent identity on retry.

# Resource safety

Use safe Rust. Bound temporary resources, release admission on cancellation, and retain needed original evidence identifiers. Do not hold a transaction across independent owner calls or expose protected contents in diagnostics.

# Errors

Distinguish UnmappedClassification / ScopeMismatch. Treat absent, rejected and unknown outcomes distinctly; recover indeterminate writes by original identity.

# Serialization

Use versioned typed form with `namespace, resource_id, context_revision, effective_interval`. Preserve exact numeric unit and presence, immutable revision and verification state; reject unsupported controlling values before mutation.

# Testing

See [S03](../../MAINTENANCE-FOUNDATION-AND-PLANNING-ACCEPTANCE-120.md#s03). **NotRun.** Exercise the invariant with matching evidence, then stale or missing evidence, and retry using the original input identity. No stock, money, safety or other owner effect may follow by inference.

**File-specific proposed acceptance (NotRun):** Synthetic office furniture concern C links external review S@1; S@2 amended with no review. Reader returns S@2 unresolved without impact classification or action.

Original acceptance trace: `rust/crates/domains/maintenance/MAINTENANCE-FOUNDATION-AND-PLANNING-ACCEPTANCE-120.md#s03`. This is design qualification only; execution and owner acceptance remain NotRun.
