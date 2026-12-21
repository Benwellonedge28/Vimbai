# Ownership

This file owns the planned Maintenance record and eligibility contract for `execution::verification`, implemented at `src/execution/verification.rs` only after applicable gates are qualified.


Exact planned placement: [pinned master](../../MAINTENANCE-DESIGN.md) at source line 1641; this is a design contract, not a source implementation or execution assertion.

# Does not own

This file does not own physical operating instructions, equipment control, safety authority, inventory custody, settlement or ledger posting. External effects require independently verified owner outcomes.

# Invariants

Compare authorized work, actual observations and completed criteria; no inferred clearance. Durable work and external workflow completion remain separate.

Reconciliation rule: Compare clerical review criteria to actual referenced documents and scope, separate from provider self-reported completion.

# Integration

```text
qualified work scope and originating operation
   ↓
execution::verification
   ↓
Maintenance execution and lifecycle readers
```

Bind scope and governing edition first; preserve source authority and prior durable facts.

# Scalability

No semantic limit is imposed on eligible scoped records. Process bounded work with continuation and record exact verified coverage; no partial batch is silently qualified.

# Determinism

Use qualified effective clock, immutable scope and original operation identity. Sequence observations and decisions using authoritative order, not arrival. Identical replay cannot create a new qualifying effect.

# Resource safety

Use safe Rust, redact before logging or disclosure, and release resource leases on cancellation. Do not hold a storage transaction over independent owner calls. This boundary cannot call machine controls.

# Errors

Distinguish ScopeConflict / OutcomeUnknown. Preserve unknown effects by original ID and reject stale or unqualified authority before changes.

# Serialization

Use versioned typed representations for `work_id, object_id, edition, original_operation, evidence_ref`. Preserve missing, withheld, zero and invalid independently, plus exact units when applicable.

# Testing

File-specific acceptance (NotRun): An office-service provider claims invoice collection complete for order W but attachment identifies order V. Verification returns scope mismatch rather than accepted W.

See [E01](../../MAINTENANCE-EXECUTION-AND-RELEASE-ACCEPTANCE-121.md#e01). **NotRun.** Assert the invariant above against the qualified fixture and its nearby missing or wrong-edition variant; replay with original IDs and check no unowned effect occurred.
