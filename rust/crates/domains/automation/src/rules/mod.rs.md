# Ownership

This file owns the rules module surface contract for Automation `rules`. The planned target `src/rules/mod.rs` appears in the [pinned master](../../AUTOMATION-DESIGN.md) at source line 970.

Exact owning design pin: [rust/crates/domains/automation/AUTOMATION-DESIGN.md:970](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/automation/AUTOMATION-DESIGN.md#L970).

# Does not own

This file does not own Workflow approval graphs, platform grants, arbitrary execution, offensive workflows, external communications, money movement or business owner effects.

# Invariants

Evaluate pure allowlisted predicates without arbitrary code. Stable priority and identity order; unresolved conflicting rules stop. A true predicate produces eligibility only, not action authority or completed effect; Workflow owns full approval and process graphs. Expose mapped local interfaces: `conflict/`, `lifecycle/`, `rule.rs`, `rule_context.rs`, `rule_definition.rs`, `rule_evaluation.rs`, `rule_explanation.rs`, `rule_priority.rs`, `rule_result.rs`, `rule_set.rs`. Importing a module is inert and gives no execution authority.

**File-specific invariant:** The future inert facade exposes exactly these declared child interface descriptors: conflict/mod.rs, lifecycle/mod.rs, rule.rs, rule_context.rs, rule_definition.rs, rule_evaluation.rs, rule_explanation.rs, rule_priority.rs, rule_result.rs, rule_set.rs. Rule facade represents authored definitions, declared priority, candidate evaluation record and explicit observed result separately. No import or enumeration performs an operation, grants rights or migrates active source. Direct owner-local child contracts: `conflict/mod.rs.md`, `lifecycle/mod.rs.md`, `rule.rs.md`, `rule_context.rs.md`, `rule_definition.rs.md`, `rule_evaluation.rs.md`, `rule_explanation.rs.md`, `rule_priority.rs.md`, `rule_result.rs.md`, `rule_set.rs.md`.

# Integration

```text
approved closed rule definitions and scoped typed evidence
   ↓
rules module surface
   ↓
deterministic eligibility and workflow handoff
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible rules module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RuleConflict`, `PredicateUnknown`, `PlanUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `RuleId`, `Version`, `InputSnapshot`, `BranchId`, `Priority`, `WorkflowRef`, `DecisionStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [K](../../AUTOMATION-ACCEPTANCE-163.md#k) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Rule R1 declared revision 1 and R1 revision 2 have different outcome labels; retain both and no effect claim.

Original acceptance trace: `rust/crates/domains/automation/AUTOMATION-ACCEPTANCE-163.md#k`. This is design qualification only; execution and owner acceptance remain NotRun.
