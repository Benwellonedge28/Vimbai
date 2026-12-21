# Ownership

This file owns the expression error contract for Automation `expressions`. The planned target `src/expressions/expression_error.rs` appears in the [pinned master](../../AUTOMATION-DESIGN.md) at source line 945.

Exact repository placement verified against pinned master line 945; planned design only, not implementation evidence.

# Does not own

This file does not own Workflow approval graphs, platform grants, arbitrary execution, offensive workflows, external communications, money movement or business owner effects.

# Invariants

Evaluate pure allowlisted predicates without arbitrary code. Stable priority and identity order; unresolved conflicting rules stop. A true predicate produces eligibility only, not action authority or completed effect; Workflow owns full approval and process graphs. Carry expression error as an explicit expressions record within approved scope, keeping planned, acknowledged and independently applied states separate.

Reconciliation rule: Keep diagnostic categories for absent operand metadata, mismatched operand type and unsupported descriptor distinct without evaluating user input or creating effects.

# Integration

```text
approved closed rule definitions and scoped typed evidence
   ↓
expression error
   ↓
deterministic eligibility and workflow handoff
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible expression error work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RuleConflict`, `PredicateUnknown`, `PlanUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `RuleId`, `Version`, `InputSnapshot`, `BranchId`, `Priority`, `WorkflowRef`, `DecisionStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Three inert diagnostic descriptors respectively report MissingOperand, TypeMismatch, and UnsupportedDescriptor; serialization round trips preserve all three categories under the same definition edition.

Apply [K](../../AUTOMATION-ACCEPTANCE-163.md#k) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
