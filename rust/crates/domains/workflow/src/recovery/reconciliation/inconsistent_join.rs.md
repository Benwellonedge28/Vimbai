# Ownership

This file owns inconsistent join for Workflow.

Exact owning design pin: [rust/crates/domains/workflow/WORKFLOW-DESIGN.md:2286](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/workflow/WORKFLOW-DESIGN.md#L2286).

# Does not own

This file does not own native scheduling infrastructure, credential issuance, financial posting or an external owner effect.

# Invariants

Planned module; absent at the pin. WORKFLOW-DESIGN.md line 2286 specifies src/recovery/reconciliation/inconsistent_join.rs.

Required behavior: Verify branch identities, required predecessors and outcome scopes, not number of completed rows.

**File-specific invariant:** Join reconciliation report preserves declared branch set and observed evidence set separately including gaps and conflicting refs. This is inert proposed record metadata, not an actual operation or source migration.

# Integration

```text
authorised process definition and qualified participant or owner evidence
   ↓
inconsistent join for Workflow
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

WA72-15 (NotRun): A recovery snapshot preserves row counts but swaps token, branch or approval linkage. Expected: Block activation and prove exact owner references, active revisions and custody of the original records.


---



### Revision 72: Inconsistent Join For Workflow

**Planned; NotRun.** `src/recovery/reconciliation/inconsistent_join.rs` is absent from `2187ba166dcc`; see [WORKFLOW-DESIGN.md](../../../WORKFLOW-DESIGN.md), pinned blob `e7c14bee03a3e730b84b5ff8c4a6ad4d7d3ad7d3`, line 2286.

Verify branch identities, required predecessors and outcome scopes, not number of completed rows.

Acceptance: WA72-15 (NotRun): A recovery snapshot preserves row counts but swaps token, branch or approval linkage. Expected: Block activation and prove exact owner references, active revisions and custody of the original records.

**File-specific proposed acceptance (NotRun):** Expected B1,B2; observed B1,B3. Report missing B2 and extra B3, no transition.

Original acceptance trace: `WA72-15`. This is design qualification only; execution and owner acceptance remain NotRun.
