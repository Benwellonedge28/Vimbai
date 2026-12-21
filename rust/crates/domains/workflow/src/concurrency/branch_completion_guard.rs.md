# Ownership

This file owns branch completion guard for Workflow.

Exact owning design pin: [rust/crates/domains/workflow/WORKFLOW-DESIGN.md:2085](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/workflow/WORKFLOW-DESIGN.md#L2085).

# Does not own

This file does not own native scheduling infrastructure, credential issuance, financial posting or an external owner effect.

# Invariants

Planned module; absent at the pin. WORKFLOW-DESIGN.md line 2085 specifies src/concurrency/branch_completion_guard.rs.

Required behavior: Record completion by branch instance and owner receipt identity, one effect per branch.

**File-specific invariant:** Branch-completion review record identifies declared branch instances and evidence references without deciding or executing join. Acceptance uses only inert synthetic records, never actual network, authority change, business effects or source migration.

# Integration

```text
authorised process definition and qualified participant or owner evidence
   ↓
branch completion guard for Workflow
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

WA72-03 (NotRun): Two required parallel branches finish together, including a duplicate receipt. Expected: Both distinct branch obligations count once, the join activates once, and unmatched/late receipts remain attributable.


---



### Revision 72: Branch Completion Guard For Workflow

**Planned; NotRun.** `src/concurrency/branch_completion_guard.rs` is absent from `2187ba166dcc`; see [WORKFLOW-DESIGN.md](../../WORKFLOW-DESIGN.md), pinned blob `e7c14bee03a3e730b84b5ff8c4a6ad4d7d3ad7d3`, line 2085.

Record completion by branch instance and owner receipt identity, one effect per branch.

Acceptance: WA72-03 (NotRun): Two required parallel branches finish together, including a duplicate receipt. Expected: Both distinct branch obligations count once, the join activates once, and unmatched/late receipts remain attributable.

**File-specific proposed acceptance (NotRun):** Expected branches B1,B2, receipts B1 twice. Report missing B2 and duplicate B1 evidence; no completion claim.

Original acceptance trace: `WA72-03`. This is design qualification only; execution and owner acceptance remain NotRun.
