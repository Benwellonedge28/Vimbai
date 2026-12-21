# Ownership

This file owns the error contract for Automation `src`. The planned target `src/error.rs` appears in the [pinned master](../AUTOMATION-DESIGN.md) at source line 384.

Exact planned location: [pinned master](../AUTOMATION-DESIGN.md) line 384; design only, not implementation or execution evidence.

# Does not own

This file does not own Workflow approval graphs, platform grants, arbitrary execution, offensive workflows, external communications, money movement or business owner effects.

# Invariants

Definitions are data for a closed approved set of internal business actions. No arbitrary scripts or live remote destinations, intrusion, offensive tasks, money movement or executing user-provided code. Defaults do not silently enable actions or grant rights. Keep effects scoped and permission-gated. Carry error as an explicit src record within approved scope, keeping planned, acknowledged and independently applied states separate.

Reconciliation rule: Error records distinguish unavailable observation from known failed outcome without losing original operation identity.

# Integration

```text
scoped authorized automation description and qualified capability metadata
   ↓
error
   ↓
inert allowed automation definitions
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible error work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CapabilityDenied`, `DefinitionInvalid`, `ApprovalMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `AutomationId`, `BookId`, `DefinitionEdition`, `CapabilityRef`, `Purpose`, `SchemaEdition`, `OwnerApproval`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Original request O1 has no owner response and O2 has explicit failure; display unknown versus failed.

Apply [J](../AUTOMATION-ACCEPTANCE-163.md#j) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
