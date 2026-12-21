# Ownership

This file owns the proposed `context::mod` maintenance boundary, with implementation planned at `src/context/mod.rs`.

Exact planned placement: [pinned master](../../MAINTENANCE-DESIGN.md) at source line 464; no source implementation or execution is asserted.

# Does not own

This file does not own equipment control, physical work procedures, stock custody, personnel authority, costing arithmetic, settlement, or ledger posting. Use qualified owner evidence for independently governed effects.

# Invariants

Expose immutable scoped context separate from provider state and global policy. Distinguish identity, permission and effect.

Compose book, actor, authority_evidence, and maintenance_context without inferring authority from a matching label or department reference. Planned direct child contracts: `actor`, `authority_evidence`, `book`, `department`, `facility`, `jurisdiction`, `maintenance_context`, `maintenance_team`, `operating_environment`, `organisation`, `validation`.

# Integration

```text
verified Book context and operation issuer
   ↓
context::mod
   ↓
qualified Maintenance application port
```

Resolve exact Book/object scope, operative evidence and reviewed edition before publishing or changing state.

# Scalability

No semantic limit is imposed on eligible maintenance objects or evidence. Admit bounded operations, stream/paginate stable results and preserve resumable progress; never equate partial processing with full coverage.

# Determinism

Pin calendar, governing rules, observed source and scope editions. Tie-break using stable IDs or committed sequence rather than arrival or wall-clock timing. Preserve original intent identity on retry.

# Resource safety

Use safe Rust. Bound temporary resources, release admission on cancellation, and retain needed original evidence identifiers. Do not hold a transaction across independent owner calls or expose protected contents in diagnostics.

# Errors

Distinguish WrongScope / RevisionConflict. Treat absent, rejected and unknown outcomes distinctly; recover indeterminate writes by original identity.

# Serialization

Use versioned typed form with `scope, operation_id, expected_revision, authority_ref`. Preserve exact numeric unit and presence, immutable revision and verification state; reject unsupported controlling values before mutation.

# Testing

File-specific proposed acceptance (NotRun): Two Books have the same chair label and actor name. Context for Book A provides A's scoped ID only; a request using B's scope is rejected without disclosure.

See [S01](../../MAINTENANCE-FOUNDATION-AND-PLANNING-ACCEPTANCE-120.md#s01). **NotRun.** Exercise the invariant with matching evidence, then stale or missing evidence, and retry using the original input identity. No stock, money, safety or other owner effect may follow by inference.
