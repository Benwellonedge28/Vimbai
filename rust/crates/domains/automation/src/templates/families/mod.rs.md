# Ownership

This file owns the templates / families module surface contract for Automation `templates/families`. The planned target `src/templates/families/mod.rs` appears in the [pinned master](../../../AUTOMATION-DESIGN.md) at source line 1812.

# Does not own

This file does not own Workflow approval graphs, platform grants, arbitrary execution, offensive workflows, external communications, money movement or business owner effects.

# Invariants

Definitions are data for a closed approved set of internal business actions. No arbitrary scripts or live remote destinations, intrusion, offensive tasks, money movement or executing user-provided code. Defaults do not silently enable actions or grant rights. Keep effects scoped and permission-gated. Expose mapped local interfaces: `accounting.rs`, `audit.rs`, `compliance.rs`, `documents.rs`, `insurance.rs`, `inventory.rs`, `investment.rs`, `payroll.rs`, `pensions.rs`, `procurement.rs`, `reconciliation.rs`, `reporting.rs`, `system_operations.rs`, `taxation.rs`, `treasury.rs`. Importing a module is inert and gives no execution authority.

Reconciliation rule: Compose only the exact locally named families catalogue child descriptors, retaining the original profile/family reference and template edition; catalogue entries are inert and cannot create tasks.

# Integration

```text
scoped authorized automation description and qualified capability metadata
   ↓
templates / families module surface
   ↓
inert allowed automation definitions
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible templates / families module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CapabilityDenied`, `DefinitionInvalid`, `ApprovalMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `AutomationId`, `BookId`, `DefinitionEdition`, `CapabilityRef`, `Purpose`, `SchemaEdition`, `OwnerApproval`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Synthetic catalogue two families entries with equal labels and different identifiers; view preserves both exact identities and no task instance, execution or owner result appears.

Apply [J](../../../AUTOMATION-ACCEPTANCE-163.md#j) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
