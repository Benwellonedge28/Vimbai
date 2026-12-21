# Ownership

This file owns the proposed `preventive::verification` maintenance boundary, with implementation planned at `src/preventive/verification.rs`.

Exact repository placement verified against pinned master line 1087; planned design only, not implementation evidence.

# Does not own

This file does not own equipment control, physical work procedures, stock custody, personnel authority, costing arithmetic, settlement, or ledger posting. Use qualified owner evidence for independently governed effects.

# Invariants

Verify sensor provenance and recurrence occurrence before emitting planned work once. Do not reset recurrence from submission or unqualified completion.

Reconciliation rule: Bind routine office equipment service review to exact schedule and completion descriptor separately.

# Integration

```text
qualified usage observations and approved service rules
   ↓
preventive::verification
   ↓
Maintenance due assessment and proposed job
```

Resolve exact Book/object scope, operative evidence and reviewed edition before publishing or changing state.

# Scalability

No semantic limit is imposed on eligible maintenance objects or evidence. Admit bounded operations, stream/paginate stable results and preserve resumable progress; never equate partial processing with full coverage.

# Determinism

Pin calendar, governing rules, observed source and scope editions. Tie-break using stable IDs or committed sequence rather than arrival or wall-clock timing. Preserve original intent identity on retry.

# Resource safety

Use safe Rust. Bound temporary resources, release admission on cancellation, and retain needed original evidence identifiers. Do not hold a transaction across independent owner calls or expose protected contents in diagnostics.

# Errors

Distinguish ReadingStale / DueUnresolved. Treat absent, rejected and unknown outcomes distinctly; recover indeterminate writes by original identity.

# Serialization

Use versioned typed form with `meter_id, scoped_object, observation_cut, unit, recurrence_edition`. Preserve exact numeric unit and presence, immutable revision and verification state; reject unsupported controlling values before mutation.

# Testing

File-specific proposed acceptance (NotRun): An office printer service completion refers to recurrence A but approval is for B; retain both and leave mismatch unresolved.

See [S06](../../MAINTENANCE-FOUNDATION-AND-PLANNING-ACCEPTANCE-120.md#s06). **NotRun.** Exercise the invariant with matching evidence, then stale or missing evidence, and retry using the original input identity. No stock, money, safety or other owner effect may follow by inference.
