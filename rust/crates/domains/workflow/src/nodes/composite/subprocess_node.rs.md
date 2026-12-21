# Ownership

This file owns the subprocess node contract for Workflow `nodes/composite`. The planned target `src/nodes/composite/subprocess_node.rs` appears in the [pinned master](../../../WORKFLOW-DESIGN.md) at source line 602.

# Does not own

This file does not own runtime engines, authorization grants, stock, payments, posting, banking, arbitrary external calls or execution of offensive workflows. It coordinates approved internal business steps only.

# Invariants

Pin graph and inputs. Deterministic branches choose only approved predicates, with explicit ambiguous/missing outcomes. Parallel joins require the selected qualifying branches, never count cancellation, timeout or skip as successful completion. Carry subprocess node as an explicit nodes / composite record within approved scope, keeping planned, acknowledged and independently applied states separate.

A subprocess descriptor maps parent and child record scope without adopting child completion as a parent receipt.

# Integration

```text
qualified graph, scoped inputs and typed owner evidence
   ↓
subprocess node
   ↓
deterministic transition admission
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible subprocess node work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `BranchAmbiguous`, `JoinIncomplete`, `TransitionConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `InstanceId`, `StepId`, `PlanRevision`, `ActivationId`, `TokenId`, `ExpectedRevision`, `InputEvidence`, `WaitStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Child review C completes while another parent dependency remains outstanding; the parent stays pending and retains original child reference.

Apply [B](../../../WORKFLOW-ACCEPTANCE-163.md#b) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
