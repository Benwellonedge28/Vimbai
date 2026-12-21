# Ownership

This file owns the planned Maintenance record and eligibility contract for `contractors::mod`, implemented at `src/contractors/mod.rs` only after applicable gates are qualified.

Exact planned placement: [pinned master](../../MAINTENANCE-DESIGN.md) at source line 1571; no source implementation or execution is asserted.

# Does not own

This file does not own physical operating instructions, equipment control, safety authority, inventory custody, settlement or ledger posting. External effects require independently verified owner outcomes.

# Invariants

Expose service-provider facts without owning liabilities, money movement or external access. An estimate, completed service, accepted delivery and financial result are independently governed.

Compose contractor_completion and contractor_acceptance with reconciliation; a supplier_invoice_reference cannot close an administrative scope gap. Planned direct child contracts: `contract_reference`, `contractor_acceptance`, `contractor_assignment`, `contractor_completion`, `contractor_reference`, `contractor_work_evidence`, `qualification_reference`, `reconciliation`, `service_scope`, `supplier_invoice_reference`.

# Integration

```text
qualified contract and service owners
   ↓
contractors::mod
   ↓
Maintenance contractor evidence and receiving owner view
```

Bind scope and governing edition first; preserve source authority and prior durable facts.

# Scalability

No semantic limit is imposed on eligible scoped records. Process bounded work with continuation and record exact verified coverage; no partial batch is silently qualified.

# Determinism

Use qualified effective clock, immutable scope and original operation identity. Sequence observations and decisions using authoritative order, not arrival. Identical replay cannot create a new qualifying effect.

# Resource safety

Use safe Rust, redact before logging or disclosure, and release resource leases on cancellation. Do not hold a storage transaction over independent owner calls. This boundary cannot call machine controls.

# Errors

Distinguish AgreementUnresolved / AcceptancePending. Preserve unknown effects by original ID and reject stale or unqualified authority before changes.

# Serialization

Use versioned typed representations for `service_id, scope, governing_agreement, owner_receipt`. Preserve missing, withheld, zero and invalid independently, plus exact units when applicable.

# Testing

File-specific proposed acceptance (NotRun): A filing cabinet service contract reports 10 items complete, accepts 7 and links an invoice for 10. Facade shows 3 unaccepted and no settlement proof.

See [E04](../../MAINTENANCE-EXECUTION-AND-RELEASE-ACCEPTANCE-121.md#e04). **NotRun.** Assert the invariant above against the qualified fixture and its nearby missing or wrong-edition variant; replay with original IDs and check no unowned effect occurred.
