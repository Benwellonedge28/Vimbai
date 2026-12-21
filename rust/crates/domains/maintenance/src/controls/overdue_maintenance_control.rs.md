# Ownership

This file owns the planned Maintenance record and eligibility contract for `controls::overdue_maintenance_control`, implemented at `src/controls/overdue_maintenance_control.rs` only after applicable gates are qualified.


Exact planned placement: [pinned master](../../MAINTENANCE-DESIGN.md) at source line 2395; this is a design contract, not a source implementation or execution assertion.

# Does not own

This file does not own physical operating instructions, equipment control, safety authority, inventory custody, settlement or ledger posting. External effects require independently verified owner outcomes.

# Invariants

Preserve missed due instance and accepted exception evidence, not a date reset. Current action-specific independent qualification cannot be replaced by a previous decision, label, or plan.

Reconciliation rule: An overdue clerical documentation review retains the original due occurrence; a later due-date edit is not historical completion evidence.

# Integration

```text
competent governing control owner
   ↓
controls::overdue_maintenance_control
   ↓
Maintenance protected transition qualification
```

Bind scope and governing edition first; preserve source authority and prior durable facts.

# Scalability

No semantic limit is imposed on eligible scoped records. Process bounded work with continuation and record exact verified coverage; no partial batch is silently qualified.

# Determinism

Use qualified effective clock, immutable scope and original operation identity. Sequence observations and decisions using authoritative order, not arrival. Identical replay cannot create a new qualifying effect.

# Resource safety

Use safe Rust, redact before logging or disclosure, and release resource leases on cancellation. Do not hold a storage transaction over independent owner calls. This boundary cannot call machine controls.

# Errors

Distinguish AuthorityUnavailable / PrerequisiteBlocked. Preserve unknown effects by original ID and reject stale or unqualified authority before changes.

# Serialization

Use versioned typed representations for `decision_id, work_scope, reviewed_edition, effective_interval`. Preserve missing, withheld, zero and invalid independently, plus exact units when applicable.

# Testing

File-specific acceptance (NotRun): A filing cabinet paperwork review due May 1 has no acceptance; moving next review date to May 8 leaves May 1 overdue with no accepted completion.

See [E02](../../MAINTENANCE-EXECUTION-AND-RELEASE-ACCEPTANCE-121.md#e02). **NotRun.** Assert the invariant above against the qualified fixture and its nearby missing or wrong-edition variant; replay with original IDs and check no unowned effect occurred.
