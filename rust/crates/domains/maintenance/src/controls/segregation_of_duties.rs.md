# Ownership

This file owns the planned Maintenance record and eligibility contract for `controls::segregation_of_duties`, implemented at `src/controls/segregation_of_duties.rs` only after applicable gates are qualified.


Exact planned placement: [pinned master](../../MAINTENANCE-DESIGN.md) at source line 2402; this is a design contract, not a source implementation or execution assertion.

# Does not own

This file does not own physical operating instructions, equipment control, safety authority, inventory custody, settlement or ledger posting. External effects require independently verified owner outcomes.

# Invariants

Verify applicable independence between performer and reviewer before eligibility. Current action-specific independent qualification cannot be replaced by a previous decision, label, or plan.

Reconciliation rule: For ordinary desk-service paperwork, retain distinct author and independent reviewer identities where policy requires this; no self-attestation advances acceptance.

# Integration

```text
competent governing control owner
   ↓
controls::segregation_of_duties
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

File-specific acceptance (NotRun): Author A submits their own review; control is unsatisfied. A qualified review by B for the same revision separately establishes review evidence.

See [E02](../../MAINTENANCE-EXECUTION-AND-RELEASE-ACCEPTANCE-121.md#e02). **NotRun.** Assert the invariant above against the qualified fixture and its nearby missing or wrong-edition variant; replay with original IDs and check no unowned effect occurred.
