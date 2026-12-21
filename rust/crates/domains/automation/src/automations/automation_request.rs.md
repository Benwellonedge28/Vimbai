# Ownership

This file owns the automation request contract for Automation `automations`. The planned target `src/automations/automation_request.rs` appears in the [pinned master](../../AUTOMATION-DESIGN.md) at source line 626.

Exact repository placement verified against [pinned master](../../AUTOMATION-DESIGN.md) line 626 for `rust/crates/domains/automation/src/automations/automation_request.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own Workflow approval graphs, platform grants, arbitrary execution, offensive workflows, external communications, money movement or business owner effects.

# Invariants

Definitions are data for a closed approved set of internal business actions. No arbitrary scripts or live remote destinations, intrusion, offensive tasks, money movement or executing user-provided code. Defaults do not silently enable actions or grant rights. Keep effects scoped and permission-gated. Carry automation request as an explicit automations record within approved scope, keeping planned, acknowledged and independently applied states separate.

Reconciliation rule: An inert request records the requested definition edition and intended scope without treating request creation as effect. This is an inert future companion only, with no source migration, active grant or dispatch.

# Integration

```text
scoped authorized automation description and qualified capability metadata
   ↓
automation request
   ↓
inert allowed automation definitions
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible automation request work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CapabilityDenied`, `DefinitionInvalid`, `ApprovalMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `AutomationId`, `BookId`, `DefinitionEdition`, `CapabilityRef`, `Purpose`, `SchemaEdition`, `OwnerApproval`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Request Q1 names D1/v1; Q2 names D1/v2; preserve each requested revision and leave outcome absent.

Case trace: [j](../../AUTOMATION-ACCEPTANCE-163.md#j).

Apply [J](../../AUTOMATION-ACCEPTANCE-163.md#j) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
