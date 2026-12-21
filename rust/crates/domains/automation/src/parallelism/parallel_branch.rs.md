# Ownership

This file owns parallel branch for Automation.

Exact owning design pin: [rust/crates/domains/automation/AUTOMATION-DESIGN.md:1189](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/automation/AUTOMATION-DESIGN.md#L1189).

# Does not own

This file does not own general queue infrastructure, unrestricted network execution, authority grants or independent financial effects.

# Invariants

Planned module; absent at the pin. AUTOMATION-DESIGN.md line 1189 specifies src/parallelism/parallel_branch.rs.

Required behavior: Use stable branch identity with original operation context. One branch receipt cannot satisfy another.

**File-specific invariant:** Branch descriptor identifies group, branch declaration and actual branch instance, each separate from observed outcome. This contract confines the proposed fixture to inert record metadata, with no actions or source migration.

# Integration

```text
authorised business trigger and scoped action evidence
   ↓
parallel branch for Automation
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

WA72-03 (NotRun): Two required parallel branches finish together, including a duplicate receipt. Expected: Both distinct branch obligations count once, the join activates once, and unmatched/late receipts remain attributable.


---



### Revision 72: Parallel Branch For Automation

**Planned; NotRun.** `src/parallelism/parallel_branch.rs` is absent from `2187ba166dcc`; see [AUTOMATION-DESIGN.md](../../AUTOMATION-DESIGN.md), pinned blob `ddc339d1dfaad15b1b94989e4f9052ed4b577a0f`, line 1189.

Use stable branch identity with original operation context. One branch receipt cannot satisfy another.

Acceptance: WA72-03 (NotRun): Two required parallel branches finish together, including a duplicate receipt. Expected: Both distinct branch obligations count once, the join activates once, and unmatched/late receipts remain attributable.

**File-specific proposed acceptance (NotRun):** Group G1 members B1,B2 have identical titles; return two identities, not one and no execution.

Original acceptance trace: `WA72-03`. This is design qualification only; execution and owner acceptance remain NotRun.


## Candidate 123: canonical branching alias reconciliation (NotRun)

Canonical branch metadata also preserves archived predicate eligibility as non-authorizing and exact definition edition; branch identity differs from eligibility and from an observed result. A separate branching module would duplicate ownership; the [pinned owner tree](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/automation/AUTOMATION-DESIGN.md#L1189) specifies this parallelism companion. No active operation, permission change or runtime migration is described.

**Proposed file-specific acceptance (NotRun).** Branches B1 and B2 in G1 share title, B1 has stale qualifier and B2 explicit unknown; distinct branch instances preserved, no completed transition.

### Archived alias semantics retained; proposed only

### Ownership

This file owns the parallel branch contract for Automation `parallelism`. The planned target `src/parallelism/parallel_branch.rs` appears in the [pinned master](../../AUTOMATION-DESIGN.md) at source line 1189.

### Does not own

This file does not own Workflow approval graphs, platform grants, arbitrary execution, offensive workflows, external communications, money movement or business owner effects.

### Invariants

Evaluate pure allowlisted predicates without arbitrary code. Stable priority and identity order; unresolved conflicting rules stop. A true predicate produces eligibility only, not action authority or completed effect; Workflow owns full approval and process graphs. For parallel branch, pin accepted graph and ordered eligible inputs. Missing token, stale result or unknown qualifier cannot be promoted to a completed transition.

### Integration

```text
approved closed rule definitions and scoped typed evidence
   ↓
parallel branch
   ↓
deterministic eligibility and workflow handoff
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

### Scalability

No semantic limit is imposed on eligible parallel branch work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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
