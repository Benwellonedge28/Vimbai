# Ownership

This file owns graph compiler for Workflow.

Exact owning design pin: [rust/crates/domains/workflow/WORKFLOW-DESIGN.md:535](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/workflow/WORKFLOW-DESIGN.md#L535).

# Does not own

This file does not own native scheduling infrastructure, credential issuance, financial posting or an external owner effect.

# Invariants

Planned module; absent at the pin. WORKFLOW-DESIGN.md line 535 specifies src/graph/compilation/graph_compiler.rs.

Required behavior: Compile immutable graph and dependency order with stable tie-breaks and zero business side effects.

**File-specific invariant:** Compiled description retains pinned definition revision and exactly referenced nodes/edges without running any task. This contract confines the proposed fixture to inert record metadata, with no actions or source migration.

# Integration

```text
authorised process definition and qualified participant or owner evidence
   ↓
graph compiler for Workflow
   ↓
authorised process coordinator or independent domain owner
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

WA72-09 (NotRun): Workflow revision changes while an old instance is waiting on a child run. Expected: Old instance pins old definition and safely resumes; incompatible migration requires explicit owner decision and history proof.


---



### Revision 72: Graph Compiler For Workflow

**Planned; NotRun.** `src/graph/compilation/graph_compiler.rs` is absent from `2187ba166dcc`; see [WORKFLOW-DESIGN.md](../../../WORKFLOW-DESIGN.md), pinned blob `e7c14bee03a3e730b84b5ff8c4a6ad4d7d3ad7d3`, line 535.

Compile immutable graph and dependency order with stable tie-breaks and zero business side effects.

Acceptance: WA72-09 (NotRun): Workflow revision changes while an old instance is waiting on a child run. Expected: Old instance pins old definition and safely resumes; incompatible migration requires explicit owner decision and history proof.

**File-specific proposed acceptance (NotRun):** Definition G1/v1 has A,B and v2 A,B,C; compiled descriptor referencing v1 lists only A,B, no tasks executed.

Original acceptance trace: `WA72-09`. This is design qualification only; execution and owner acceptance remain NotRun.
