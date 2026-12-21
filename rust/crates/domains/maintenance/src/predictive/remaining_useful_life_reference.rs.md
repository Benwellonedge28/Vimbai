# Ownership

This file owns the proposed `predictive::remaining_useful_life_reference` maintenance boundary, with implementation planned at `src/predictive/remaining_useful_life_reference.rs`.

Exact owning design pin: [rust/crates/domains/maintenance/MAINTENANCE-DESIGN.md:1116](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/maintenance/MAINTENANCE-DESIGN.md#L1116).

# Does not own

This file does not own equipment control, physical work procedures, stock custody, personnel authority, costing arithmetic, settlement, or ledger posting. Use qualified owner evidence for independently governed effects.

# Invariants

Distinguish estimates and forecast bands from competent approved life limits. Advisory output cannot grant protected authority or certify condition.

**File-specific invariant:** An ordinary office furniture administrative analysis document reference remains distinct from asset lifecycle or service decision; do not calculate remaining life or recommend intervention.

# Integration

```text
verified observations, inspections and model evidence
   ↓
predictive::remaining_useful_life_reference
   ↓
Maintenance condition/forecast and review
```

Resolve exact Book/object scope, operative evidence and reviewed edition before publishing or changing state.

# Scalability

No semantic limit is imposed on eligible maintenance objects or evidence. Admit bounded operations, stream/paginate stable results and preserve resumable progress; never equate partial processing with full coverage.

# Determinism

Pin calendar, governing rules, observed source and scope editions. Tie-break using stable IDs or committed sequence rather than arrival or wall-clock timing. Preserve original intent identity on retry.

# Resource safety

Use safe Rust. Bound temporary resources, release admission on cancellation, and retain needed original evidence identifiers. Do not hold a transaction across independent owner calls or expose protected contents in diagnostics.

# Errors

Distinguish MeasurementUnavailable / IncomparableInput. Treat absent, rejected and unknown outcomes distinctly; recover indeterminate writes by original identity.

# Serialization

Use versioned typed form with `object_id, configuration_edition, source_cut, unit, evidence_ref`. Preserve exact numeric unit and presence, immutable revision and verification state; reject unsupported controlling values before mutation.

# Testing

See [S07](../../MAINTENANCE-FOUNDATION-AND-PLANNING-ACCEPTANCE-120.md#s07). **NotRun.** Exercise the invariant with matching evidence, then stale or missing evidence, and retry using the original input identity. No stock, money, safety or other owner effect may follow by inference.

**File-specific proposed acceptance (NotRun):** A desk lifecycle report references analysis document L@1, later L@2 lacks review. Reader preserves L@1 historical and L@2 pending without replacement decision.

Original acceptance trace: `rust/crates/domains/maintenance/MAINTENANCE-FOUNDATION-AND-PLANNING-ACCEPTANCE-120.md#s07`. This is design qualification only; execution and owner acceptance remain NotRun.
