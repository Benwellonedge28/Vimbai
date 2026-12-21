# Ownership

This file owns the proposed `functional_locations::mod` maintenance boundary, with implementation planned at `src/functional_locations/mod.rs`.

Exact planned placement: [pinned master](../../MAINTENANCE-DESIGN.md) at source line 588; no source implementation or execution is asserted.

# Does not own

This file does not own equipment control, physical work procedures, stock custody, personnel authority, costing arithmetic, settlement, or ledger posting. Use qualified owner evidence for independently governed effects.

# Invariants

Expose location structure and history; no ownership or custody by inference. Use effective-dated context, not presentation names or out-of-date classifications.

Compose functional_location, location_assignment and location_history to resolve administrative office furniture assignments at the recorded edition. Planned direct child contracts: `equipment_position`, `facility_reference`, `functional_location`, `location_assignment`, `location_hierarchy`, `location_history`, `operating_area`, `production_area`, `validation`.

# Integration

```text
verified site context and governing classification evidence
   ↓
functional_locations::mod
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

File-specific proposed acceptance (NotRun): Desk D moves from room R revision 1 to R' revision 2; prior order still names R despite both rooms sharing a display label.

See [S03](../../MAINTENANCE-FOUNDATION-AND-PLANNING-ACCEPTANCE-120.md#s03). **NotRun.** Exercise the invariant with matching evidence, then stale or missing evidence, and retry using the original input identity. No stock, money, safety or other owner effect may follow by inference.
