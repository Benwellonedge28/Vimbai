# Ownership

This file owns parallel execution for Automation.

Exact owning design pin: [rust/crates/domains/automation/AUTOMATION-DESIGN.md:1190](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/automation/AUTOMATION-DESIGN.md#L1190).

# Does not own

This file does not own general queue infrastructure, unrestricted network execution, authority grants or independent financial effects.

# Invariants

Planned module; absent at the pin. AUTOMATION-DESIGN.md line 1190 specifies src/parallelism/parallel_execution.rs.

Required behavior: Admission only on independent effects with applicable native concurrency/lease and scoped capacity.

**File-specific invariant:** The parallel execution descriptor distinguishes logical group and separate realized branch instances and their stored labels. This contract confines the proposed fixture to inert record metadata, with no actions or source migration.

# Integration

```text
authorised business trigger and scoped action evidence
   ↓
parallel execution for Automation
   ↓
authorised runtime and domain-effect consumer
```

# Scalability

No semantic limit is imposed on qualified workflow instances, occurrences or retained receipts. Page by stable scope and enforce explicit memory and work budgets.

# Determinism

Freeze scope, workflow cut, versions, owner evidence and stable ordering. Use exact amounts and versioned rounding or conversion policy.

# Resource safety

Safe Rust only. Use checked resources and bounded pages. Cancellation must preserve prior authoritative effects and their receipts.

# Errors

Distinguish validation, unauthorized scope, conflict, insufficient capacity, unsupported and unknown outcome. Do not expose protected details or infer success from missing evidence.

# Serialization

Version persisted or exchanged evidence. Bind scope, definition and step identity, receipt type, revision and original operation reference. Do not serialize credentials; transient state has no independent wire format.

# Testing

WA72-02 (NotRun): Two workers race to execute the same occurrence and one later loses its lease. Expected: One logical owner effect; expired worker cannot update the current checkpoint. A lease alone doesn't qualify outcome.


---



### Revision 72: Parallel Execution For Automation

**Planned; NotRun.** `src/parallelism/parallel_execution.rs` is absent from `2187ba166dcc`; see [AUTOMATION-DESIGN.md](../../AUTOMATION-DESIGN.md), pinned blob `ddc339d1dfaad15b1b94989e4f9052ed4b577a0f`, line 1190.

Admission only on independent effects with applicable native concurrency/lease and scoped capacity.

Acceptance: WA72-02 (NotRun): Two workers race to execute the same occurrence and one later loses its lease. Expected: One logical owner effect; expired worker cannot update the current checkpoint. A lease alone doesn't qualify outcome.

**File-specific proposed acceptance (NotRun):** Runs R1 and R2 refer to same group G1 but instances X1,X2 and X3,X4; show distinct instance collections, no action.

Original acceptance trace: `WA72-02`. This is design qualification only; execution and owner acceptance remain NotRun.


## Candidate 123: canonical branching alias reconciliation (NotRun)

Parallel execution metadata preserves logical group and exact graph revision, and retains per-branch observations independently of admitted or completed business effects. A separate branching module would duplicate ownership; the [pinned owner tree](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/automation/AUTOMATION-DESIGN.md#L1190) specifies this parallelism companion. No active operation, permission change or runtime migration is described.

**Proposed file-specific acceptance (NotRun).** Group G1/v1 run R1 has observed branch X1 with eligible label only, X2 absent. Run R2 cites G1/v2. No inferred completion for R1 and no merging across revisions.

### Archived alias semantics retained; proposed only

### Ownership

This file owns the parallel execution contract for Automation `parallelism`. The planned target `src/parallelism/parallel_execution.rs` appears in the [pinned master](../../AUTOMATION-DESIGN.md) at source line 1190.

### Does not own

This file does not own Workflow approval graphs, platform grants, arbitrary execution, offensive workflows, external communications, money movement or business owner effects.

### Invariants

Evaluate pure allowlisted predicates without arbitrary code. Stable priority and identity order; unresolved conflicting rules stop. A true predicate produces eligibility only, not action authority or completed effect; Workflow owns full approval and process graphs. For parallel execution, accept only an owned approved business capability with typed input. No arbitrary URLs, scripts, network probing, external contacts or unauthorized effects. Independently verify result status.

### Integration

```text
approved closed rule definitions and scoped typed evidence
   ↓
parallel execution
   ↓
deterministic eligibility and workflow handoff
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

### Scalability

No semantic limit is imposed on eligible parallel execution work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

### Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

### Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

### Errors

Return `RuleConflict`, `PredicateUnknown`, `PlanUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

### Serialization

Version `RuleId`, `Version`, `InputSnapshot`, `BranchId`, `Priority`, `WorkflowRef`, `DecisionStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

### Testing

Apply [K](../../AUTOMATION-ACCEPTANCE-163.md#k) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
