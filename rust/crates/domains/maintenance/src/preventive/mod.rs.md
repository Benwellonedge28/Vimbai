# Ownership

This file owns the proposed `preventive::mod` maintenance boundary, with implementation planned at `src/preventive/mod.rs`.

Exact owning design pin: [rust/crates/domains/maintenance/MAINTENANCE-DESIGN.md:1068](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/maintenance/MAINTENANCE-DESIGN.md#L1068).

# Does not own

This file does not own equipment control, physical work procedures, stock custody, personnel authority, costing arithmetic, settlement, or ledger posting. Use qualified owner evidence for independently governed effects.

# Invariants

Expose preventive service scheduling with no allocation or actual work semantics. Do not reset recurrence from submission or unqualified completion.

**File-specific invariant:** Expose independently reported office furniture maintenance calendar and completed-service-document references without executing work or resetting schedules from submissions. Direct owner-local child contracts: `calendar_based/mod.rs.md`, `combined_triggers/mod.rs.md`, `interval_definition.rs.md`, `missed_service.rs.md`, `preventive_plan.rs.md`, `service_completion.rs.md`, `usage_based/mod.rs.md`, `verification.rs.md`.

# Integration

```text
qualified usage observations and approved service rules
   ↓
preventive::mod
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

See [S06](../../MAINTENANCE-FOUNDATION-AND-PLANNING-ACCEPTANCE-120.md#s06). **NotRun.** Exercise the invariant with matching evidence, then stale or missing evidence, and retry using the original input identity. No stock, money, safety or other owner effect may follow by inference.

**File-specific proposed acceptance (NotRun):** A furniture planned-service note is submitted, independent review/completion receipt absent. Reader preserves schedule and provisional status.

Original acceptance trace: `rust/crates/domains/maintenance/MAINTENANCE-FOUNDATION-AND-PLANNING-ACCEPTANCE-120.md#s06`. This is design qualification only; execution and owner acceptance remain NotRun.
