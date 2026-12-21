# Ownership

This file owns the proposed `requests::mod` maintenance boundary, with implementation planned at `src/requests/mod.rs`.

Exact planned placement: [pinned master](../../MAINTENANCE-DESIGN.md) at source line 1342; no source implementation or execution is asserted.

# Does not own

This file does not own equipment control, physical work procedures, stock custody, personnel authority, costing arithmetic, settlement, or ledger posting. Use qualified owner evidence for independently governed effects.

# Invariants

Expose maintenance intake without creating qualified work or service state automatically. Use explicit proposal, confirmed reservation, authorized work and execution states.

Compose request_identity, duplicate_request and conversion_to_work_order; a second submission cannot create a second administrative work order for the same reviewed intent. Planned direct child contracts: `condition_request`, `conversion_to_work_order`, `customer_request_reference`, `duplicate_request`, `failure_request`, `inspection_request`, `maintenance_request`, `operator_request`, `request_acceptance`, `request_identity`, `request_priority`, `request_rejection`, `request_source`, `request_validation`, `scheduled_request`.

# Integration

```text
verified Maintenance need and provider availability
   ↓
requests::mod
   ↓
Maintenance approved scheduling or work-order interface
```

Resolve exact Book/object scope, operative evidence and reviewed edition before publishing or changing state.

# Scalability

No semantic limit is imposed on eligible maintenance objects or evidence. Admit bounded operations, stream/paginate stable results and preserve resumable progress; never equate partial processing with full coverage.

# Determinism

Pin calendar, governing rules, observed source and scope editions. Tie-break using stable IDs or committed sequence rather than arrival or wall-clock timing. Preserve original intent identity on retry.

# Resource safety

Use safe Rust. Bound temporary resources, release admission on cancellation, and retain needed original evidence identifiers. Do not hold a transaction across independent owner calls or expose protected contents in diagnostics.

# Errors

Distinguish CapacityConflict / OutcomeUnknown. Treat absent, rejected and unknown outcomes distinctly; recover indeterminate writes by original identity.

# Serialization

Use versioned typed form with `operation_id, work_scope, revision, interval, reservation_ref`. Preserve exact numeric unit and presence, immutable revision and verification state; reject unsupported controlling values before mutation.

# Testing

File-specific proposed acceptance (NotRun): Two identical cabinet service requests use operation K and reviewed request R; facade returns one request and one linked work order even after reply loss.

See [S05](../../MAINTENANCE-FOUNDATION-AND-PLANNING-ACCEPTANCE-120.md#s05). **NotRun.** Exercise the invariant with matching evidence, then stale or missing evidence, and retry using the original input identity. No stock, money, safety or other owner effect may follow by inference.
