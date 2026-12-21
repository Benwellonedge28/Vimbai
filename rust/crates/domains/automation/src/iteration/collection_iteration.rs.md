# Ownership

This file owns the collection iteration contract for Automation `iteration`. The planned target `src/iteration/collection_iteration.rs` appears in the [pinned master](../../AUTOMATION-DESIGN.md) at source line 1178.

Exact owning design pin: [rust/crates/domains/automation/AUTOMATION-DESIGN.md:1178](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/automation/AUTOMATION-DESIGN.md#L1178).

# Does not own

This file does not own Workflow approval graphs, platform grants, arbitrary execution, offensive workflows, external communications, money movement or business owner effects.

# Invariants

Evaluate pure allowlisted predicates without arbitrary code. Stable priority and identity order; unresolved conflicting rules stop. A true predicate produces eligibility only, not action authority or completed effect; Workflow owns full approval and process graphs. Carry collection iteration as an explicit iteration record within approved scope, keeping planned, acknowledged and independently applied states separate.

**File-specific invariant:** An iteration description records collection snapshot identity and original item identities, separately from processing completion. This contract confines the proposed fixture to inert record metadata, with no actions or source migration.

# Integration

```text
approved closed rule definitions and scoped typed evidence
   ↓
collection iteration
   ↓
deterministic eligibility and workflow handoff
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible collection iteration work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** Snapshots S1=[I1,I2] and S2=[I1,I3] with equal lengths have distinct declared members; retain exact lists and no processing results.

Original acceptance trace: `rust/crates/domains/automation/AUTOMATION-ACCEPTANCE-163.md#k`. This is design qualification only; execution and owner acceptance remain NotRun.
