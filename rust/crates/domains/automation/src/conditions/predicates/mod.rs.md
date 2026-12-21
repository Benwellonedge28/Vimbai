# Ownership

This file owns the conditions / predicates module surface contract for Automation `conditions/predicates`. The planned target `src/conditions/predicates/mod.rs` appears in the [pinned master](../../../AUTOMATION-DESIGN.md) at source line 918.

# Does not own

This file does not own Workflow approval graphs, platform grants, arbitrary execution, offensive workflows, external communications, money movement or business owner effects.

# Invariants

Evaluate pure allowlisted predicates without arbitrary code. Stable priority and identity order; unresolved conflicting rules stop. A true predicate produces eligibility only, not action authority or completed effect; Workflow owns full approval and process graphs. Expose mapped local interfaces: `comparison.rs`, `equality.rs`, `existence.rs`, `membership.rs`, `monetary.rs`, `range.rs`, `state.rs`, `temporal.rs`. Importing a module is inert and gives no execution authority.

# Integration

```text
approved closed rule definitions and scoped typed evidence
   ↓
conditions / predicates module surface
   ↓
deterministic eligibility and workflow handoff
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible conditions / predicates module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RuleConflict`, `PredicateUnknown`, `PlanUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `RuleId`, `Version`, `InputSnapshot`, `BranchId`, `Priority`, `WorkflowRef`, `DecisionStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Verify exactly 8 direct owner-local descriptor child names and no others. Two predicate descriptors share a displayed label but represent different value kinds and editions; keep independent identities, with absent evidence not equal to false. The facade is inert administrative composition; importing it does not trigger any operation.

Apply [K](../../../AUTOMATION-ACCEPTANCE-163.md#k) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
