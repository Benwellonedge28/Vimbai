# Ownership

This file owns the state machine module surface contract for Automation `state_machine`. The planned target `src/state_machine/mod.rs` appears in the [pinned master](../../AUTOMATION-DESIGN.md) at source line 1292.

Exact owning design pin: [rust/crates/domains/automation/AUTOMATION-DESIGN.md:1292](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/automation/AUTOMATION-DESIGN.md#L1292).

# Does not own

This file does not own Workflow approval graphs, platform grants, arbitrary execution, offensive workflows, external communications, money movement or business owner effects.

# Invariants

Evaluate pure allowlisted predicates without arbitrary code. Stable priority and identity order; unresolved conflicting rules stop. A true predicate produces eligibility only, not action authority or completed effect; Workflow owns full approval and process graphs. Expose mapped local interfaces: `execution_state.rs`, `invalid_transition.rs`, `state_reconstruction.rs`, `state_transition.rs`, `state_validation.rs`, `terminal_state.rs`, `transition_effect.rs`, `transition_guard.rs`, `transition_receipt.rs`. Importing a module is inert and gives no execution authority.

**File-specific invariant:** The future inert facade exposes exactly these declared child interface descriptors: execution_state.rs, invalid_transition.rs, state_reconstruction.rs, state_transition.rs, state_validation.rs, terminal_state.rs, transition_effect.rs, transition_guard.rs, transition_receipt.rs. State/transition catalogue fields preserve recorded source state and candidate/observed transition metadata independently of owner-effect result. No import or enumeration performs an operation, grants rights or migrates active source. Direct owner-local child contracts: `execution_state.rs.md`, `invalid_transition.rs.md`, `state_reconstruction.rs.md`, `state_transition.rs.md`, `state_validation.rs.md`, `terminal_state.rs.md`, `transition_effect.rs.md`, `transition_guard.rs.md`, `transition_receipt.rs.md`.

# Integration

```text
approved closed rule definitions and scoped typed evidence
   ↓
state machine module surface
   ↓
deterministic eligibility and workflow handoff
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible state machine module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** Recorded state Pending and proposed Complete transition lack receipt; catalogue shows unresolved change without performing transition.

Original acceptance trace: `rust/crates/domains/automation/AUTOMATION-ACCEPTANCE-163.md#k`. This is design qualification only; execution and owner acceptance remain NotRun.
