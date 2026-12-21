# Ownership

This file owns the planned Maintenance record and eligibility contract for `workforce::mod`, implemented at `src/workforce/mod.rs` only after applicable gates are qualified.

Exact planned placement: [pinned master](../../MAINTENANCE-DESIGN.md) at source line 1490; no source implementation or execution is asserted.

# Does not own

This file does not own physical operating instructions, equipment control, safety authority, inventory custody, settlement or ledger posting. External effects require independently verified owner outcomes.

# Invariants

Expose scoped Maintenance labour facts; Workforce/Payroll remain authoritative. Durable work and external workflow completion remain separate.

Compose labour_activity, actual_work_duration, labour_assignment and reconciliation as distinct administrative records; neither observed time nor a contractor label proves payroll approval. Planned direct child contracts: `actual_work_duration`, `authorisation_reference`, `certification_reference`, `competence_requirement`, `contractor_labour_reference`, `labour_activity`, `labour_assignment`, `maintenance_team_reference`, `overtime_evidence`, `qualification_reference`, `reconciliation`, `technician_reference`.

# Integration

```text
qualified work scope and originating operation
   ↓
workforce::mod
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

File-specific proposed acceptance (NotRun): A furniture records clerk reports 30 minutes and has no accepted payroll input; facade distinguishes 30 observed and absent approved quantity.

See [E01](../../MAINTENANCE-EXECUTION-AND-RELEASE-ACCEPTANCE-121.md#e01). **NotRun.** Assert the invariant above against the qualified fixture and its nearby missing or wrong-edition variant; replay with original IDs and check no unowned effect occurred.
