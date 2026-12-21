# Ownership

This file owns the proposed `classifications::mod` maintenance boundary, with implementation planned at `src/classifications/mod.rs`.

Exact planned placement: [pinned master](../../MAINTENANCE-DESIGN.md) at source line 542; no source implementation or execution is asserted.

# Does not own

This file does not own equipment control, physical work procedures, stock custody, personnel authority, costing arithmetic, settlement, or ledger posting. Use qualified owner evidence for independently governed effects.

# Invariants

Expose taxonomy lookup and approved history without defining outside standards. Use effective-dated context, not presentation names or out-of-date classifications.

Compose equipment_classification and work_classification with validation using scoped classification IDs and pinned edition; equality of a display label does not identify the category. Planned direct child contracts: `component_classification`, `condition_classification`, `criticality_classification`, `defect_classification`, `equipment_classification`, `failure_classification`, `maintenance_classification`, `resource_classification`, `validation`, `work_classification`.

# Integration

```text
verified site context and governing classification evidence
   ↓
classifications::mod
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

File-specific proposed acceptance (NotRun): Two furniture-record categories both labeled Office at different IDs and editions resolve independently; validation rejects a request using label alone.

See [S03](../../MAINTENANCE-FOUNDATION-AND-PLANNING-ACCEPTANCE-120.md#s03). **NotRun.** Exercise the invariant with matching evidence, then stale or missing evidence, and retry using the original input identity. No stock, money, safety or other owner effect may follow by inference.
