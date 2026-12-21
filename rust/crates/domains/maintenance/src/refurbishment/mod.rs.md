# Ownership

This file owns the planned Maintenance record and eligibility contract for `refurbishment::mod`, implemented at `src/refurbishment/mod.rs` only after applicable gates are qualified.

Exact planned location: [pinned master](../../MAINTENANCE-DESIGN.md) line 1723; design only, not implementation or execution evidence.

# Does not own

This file does not own physical operating instructions, equipment control, safety authority, inventory custody, settlement or ledger posting. External effects require independently verified owner outcomes.

# Invariants

Expose refurbishment status without accepting technical risk or determining accounting treatment. Technical completion, accepted handover, asset accounting and authority to operate are separate.

Reconciliation rule: Refurbishment proposal, supplied results and subsequent verification remain distinct documentary stages. Exact direct child contracts: `condition_after.rs`, `condition_before.rs`, `expected_service_life_evidence.rs`, `financial_assessment_request.rs`, `performance_evidence.rs`, `refurbishment_requirement.rs`, `restoration_scope.rs`, `verification.rs`.

# Integration

```text
competent project and equipment evidence owners
   ↓
refurbishment::mod
   ↓
Maintenance scoped readiness and handover view
```

Bind scope and governing edition first; preserve source authority and prior durable facts.

# Scalability

No semantic limit is imposed on eligible scoped records. Process bounded work with continuation and record exact verified coverage; no partial batch is silently qualified.

# Determinism

Use qualified effective clock, immutable scope and original operation identity. Sequence observations and decisions using authoritative order, not arrival. Identical replay cannot create a new qualifying effect.

# Resource safety

Use safe Rust, redact before logging or disclosure, and release resource leases on cancellation. Do not hold a storage transaction over independent owner calls. This boundary cannot call machine controls.

# Errors

Distinguish ConfigurationConflict / ReleasePending. Preserve unknown effects by original ID and reject stale or unqualified authority before changes.

# Serialization

Use versioned typed representations for `equipment_id, configuration_edition, work_scope, owner_evidence`. Preserve missing, withheld, zero and invalid independently, plus exact units when applicable.

# Testing

File-specific proposed acceptance (NotRun): R1 proposal and R2 observed completion coexist; review notes for R1 must not qualify R2.

See [E06](../../MAINTENANCE-EXECUTION-AND-RELEASE-ACCEPTANCE-121.md#e06). **NotRun.** Assert the invariant above against the qualified fixture and its nearby missing or wrong-edition variant; replay with original IDs and check no unowned effect occurred.
