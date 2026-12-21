# Ownership

This file owns the automations / legacy module surface contract for Automation `automations/legacy`. The planned target `src/automations/legacy/mod.rs` appears in the [pinned master](../../../AUTOMATION-DESIGN.md) at source line 639.

Exact repository placement verified against [pinned master](../../../AUTOMATION-DESIGN.md) line 639 for `rust/crates/domains/automation/src/automations/legacy/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own Workflow approval graphs, platform grants, arbitrary execution, offensive workflows, external communications, money movement or business owner effects.

# Invariants

Definitions are data for a closed approved set of internal business actions. No arbitrary scripts or live remote destinations, intrusion, offensive tasks, money movement or executing user-provided code. Defaults do not silently enable actions or grant rights. Keep effects scoped and permission-gated. Expose mapped local interfaces: `compatibility_adapter.rs`, `legacy_rule.rs`, `legacy_rule_request.rs`, `legacy_rule_response.rs`. Importing a module is inert and gives no execution authority.

Reconciliation rule: The inert legacy facade covers exactly legacy_rule.rs, legacy_rule_request.rs, legacy_rule_response.rs and compatibility_adapter.rs; it preserves source records without enabling execution or replacing the active flat automations.rs.

Exact direct planned child contracts: `compatibility_adapter.rs.md`, `legacy_rule.rs.md`, `legacy_rule_request.rs.md`, `legacy_rule_response.rs.md`.

# Integration

```text
scoped authorized automation description and qualified capability metadata
   ↓
automations / legacy module surface
   ↓
inert allowed automation definitions
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible automations / legacy module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CapabilityDenied`, `DefinitionInvalid`, `ApprovalMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `AutomationId`, `BookId`, `DefinitionEdition`, `CapabilityRef`, `Purpose`, `SchemaEdition`, `OwnerApproval`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Enumerate four qualified child descriptors; a hypothetical fifth name is absent, and an unknown legacy mapping in a child remains unresolved without enabling execution.

Case trace: [j](../../../AUTOMATION-ACCEPTANCE-163.md#j).

Apply [J](../../../AUTOMATION-ACCEPTANCE-163.md#j) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
