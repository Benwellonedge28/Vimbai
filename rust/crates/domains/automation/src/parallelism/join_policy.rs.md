<!-- Automation join policy contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the join policy contract for Automation `parallelism`. The planned target `src/parallelism/join_policy.rs` appears in the pinned master at source line 1191.

# Does not own

This file does not own Workflow approval graphs, platform grants, arbitrary execution, offensive workflows, external communications, money movement or business owner effects; no actions or permissions are applied by this read model; no external dispatch, physical control, or financial effect.

# Invariants

Evaluate pure allowlisted predicates without arbitrary code. Stable priority and identity order; unresolved conflicting rules stop. A true predicate produces eligibility only, not action authority or completed effect; Workflow owns full approval and process graphs. For join policy, pin accepted graph and ordered eligible inputs. Missing token, stale result or unknown qualifier cannot be promoted to a completed transition.

# Integration

~~~text
approved closed rule definitions and scoped typed evidence
   ↓
Automation join policy contract
   ↓
deterministic eligibility and workflow handoff
~~~

# Scalability

No semantic limit is imposed on eligible join policy work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RuleConflict`, `PredicateUnknown`, `PlanUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `RuleId`, `Version`, `InputSnapshot`, `BranchId`, `Priority`, `WorkflowRef`, `DecisionStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Two eligible rules conflict at same rank and no approved tie rule. Return explicit conflict and do not enqueue effect. Replay with permuted observations preserves candidate set. Verify the join policy result tracks its own scoped evidence; an unavailable owner result stays unresolved.


## Candidate 123: canonical historical companion reconciliation (NotRun)

Reconcile prior generic branch eligibility language with the exact archived JoinPolicy contract: the declared policy kind/edition and qualified branch-evidence identity set are independent of an observed combined outcome. No repeated receipt counts as a new member; existing distinct branch observations are preserved. The [pinned owner tree](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/automation/AUTOMATION-DESIGN.md#L1191) specifies the single canonical companion. Existing design bytes remain authoritative; these proposed record rules do not trigger any actual operation or source migration.

**Proposed file-specific acceptance (NotRun).** A declared all-members policy references B1,B2. Historical receipt labels from B1 are repeated twice with B2 absent; report B2 missing and do not mark complete. A separate fixture carrying B2 evidence retains that evidence once without executing the join.

### Archived historical semantics retained; proposed only

### Ownership

This file owns join policy for Automation.

### Does not own

This file does not own general queue infrastructure, unrestricted network execution, authority grants or independent financial effects.

### Invariants

Planned module; absent at the pin. AUTOMATION-DESIGN.md line 1191 specifies src/parallelism/join_policy.rs.

Required behavior: Pin all/first/quorum semantics and compatibility with irreversible effects; persist qualified join atomically.

### Integration

```text
authorised business trigger and scoped action evidence
   ↓
join policy for Automation
   ↓
authorised runtime and domain-effect consumer
```

### Scalability

No semantic limit is imposed on qualified workflow instances, occurrences or retained receipts. Page by stable scope and enforce explicit memory and work budgets.

### Determinism

Freeze scope, workflow cut, versions, owner evidence and stable ordering. Use exact amounts and versioned rounding or conversion policy.

### Resource safety

Safe Rust only. Use checked resources and bounded pages. Cancellation must preserve prior authoritative effects and their receipts.

### Errors

Distinguish validation, unauthorized scope, conflict, insufficient capacity, unsupported and unknown outcome. Do not expose protected details or infer success from missing evidence.

### Serialization

Version persisted or exchanged evidence. Bind scope, definition and step identity, receipt type, revision and original operation reference. Do not serialize credentials; transient state has no independent wire format.

### Testing

WA72-03 (NotRun): Two required parallel branches finish together, including a duplicate receipt. Expected: Both distinct branch obligations count once, the join activates once, and unmatched/late receipts remain attributable.


---



##### Revision 72: Join Policy For Automation

**Planned; NotRun.** `src/parallelism/join_policy.rs` is absent from `2187ba166dcc`; see [AUTOMATION-DESIGN.md](../../AUTOMATION-DESIGN.md), pinned blob `ddc339d1dfaad15b1b94989e4f9052ed4b577a0f`, line 1191.

Pin all/first/quorum semantics and compatibility with irreversible effects; persist qualified join atomically.

Acceptance: WA72-03 (NotRun): Two required parallel branches finish together, including a duplicate receipt. Expected: Both distinct branch obligations count once, the join activates once, and unmatched/late receipts remain attributable.
