# Ownership

This file owns parallel approval for Workflow.

Exact owning design pin: [rust/crates/domains/workflow/WORKFLOW-DESIGN.md:940](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/workflow/WORKFLOW-DESIGN.md#L940).

# Does not own

This file does not own native scheduling infrastructure, credential issuance, financial posting or an external owner effect.

# Invariants

Planned module; absent at the pin. WORKFLOW-DESIGN.md line 940 specifies src/approvals/models/parallel_approval.rs.

Required behavior: Vote and branch closures can arrive concurrently; gather distinct eligible receipts once.

**File-specific invariant:** Parallel-review model description retains declared branch-review references and source policy revision, not completion or authorization. This is inert proposed record metadata, not an actual operation, permission decision or source migration.

# Integration

```text
authorised process definition and qualified participant or owner evidence
   ↓
parallel approval for Workflow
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



### Revision 72: Parallel Approval For Workflow

**Planned; NotRun.** `src/approvals/models/parallel_approval.rs` is absent from `2187ba166dcc`; see [WORKFLOW-DESIGN.md](../../../WORKFLOW-DESIGN.md), pinned blob `e7c14bee03a3e730b84b5ff8c4a6ad4d7d3ad7d3`, line 940.

Vote and branch closures can arrive concurrently; gather distinct eligible receipts once.

Acceptance: WA72-03 (NotRun): Two required parallel branches finish together, including a duplicate receipt. Expected: Both distinct branch obligations count once, the join activates once, and unmatched/late receipts remain attributable.

**File-specific proposed acceptance (NotRun):** Expected review refs R1,R2 while observations reference R1 only; expose missing R2 without finalizing review.

Original acceptance trace: `WA72-03`. This is design qualification only; execution and owner acceptance remain NotRun.
