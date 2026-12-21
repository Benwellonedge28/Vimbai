# Ownership

This file owns the dependencies module surface contract for Automation `dependencies`. The planned target `src/dependencies/mod.rs` appears in the [pinned master](../../AUTOMATION-DESIGN.md) at source line 1140.

Exact planned location: [pinned master](../../AUTOMATION-DESIGN.md) line 1140; design only, not implementation or execution evidence.

# Does not own

This file does not own Workflow approval graphs, platform grants, arbitrary execution, offensive workflows, external communications, money movement or business owner effects.

# Invariants

Definitions are data for a closed approved set of internal business actions. No arbitrary scripts or live remote destinations, intrusion, offensive tasks, money movement or executing user-provided code. Defaults do not silently enable actions or grant rights. Keep effects scoped and permission-gated. Expose mapped local interfaces: `cycle_detection.rs`, `dependency.rs`, `dependency_failure.rs`, `dependency_graph.rs`, `dependency_resolution.rs`, `dependency_satisfaction.rs`, `dependency_type.rs`, `dependency_validation.rs`, `duplicate_dependency.rs`, `missing_dependency.rs`, `topological_order.rs`. Importing a module is inert and gives no execution authority.

Reconciliation rule: Dependency descriptors retain exact source and target revisions and cannot infer completion from graph presence. Exact direct child contracts: `cycle_detection.rs`, `dependency.rs`, `dependency_failure.rs`, `dependency_graph.rs`, `dependency_resolution.rs`, `dependency_satisfaction.rs`, `dependency_type.rs`, `dependency_validation.rs`, `duplicate_dependency.rs`, `missing_dependency.rs`, `topological_order.rs`.

# Integration

```text
scoped authorized automation description and qualified capability metadata
   ↓
dependencies module surface
   ↓
inert allowed automation definitions
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible dependencies module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CapabilityDenied`, `DefinitionInvalid`, `ApprovalMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `AutomationId`, `BookId`, `DefinitionEdition`, `CapabilityRef`, `Purpose`, `SchemaEdition`, `OwnerApproval`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Dependency D1 links A1 and B1, while B1 result absent; record link and unknown result.

Apply [J](../../AUTOMATION-ACCEPTANCE-163.md#j) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
