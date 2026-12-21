# Ownership

This file owns maker checker binding for Workflow.

Exact owning design pin: [rust/crates/domains/workflow/WORKFLOW-DESIGN.md:950](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/workflow/WORKFLOW-DESIGN.md#L950).

# Does not own

This file does not own native scheduling infrastructure, credential issuance, financial posting or an external owner effect.

# Invariants

Planned module; absent at the pin. WORKFLOW-DESIGN.md line 950 specifies src/approvals/controls/maker_checker_binding.rs.

Required behavior: Verify maker and checker are eligible distinct canonical principals under current Security policy; no mutable-role inference.

**File-specific invariant:** Review metadata keeps maker and checker evidence references distinct; missing or identical references cannot establish independently reviewed status. Acceptance uses only inert synthetic records, never actual network, authority change, business effects or source migration.

# Integration

```text
authorised process definition and qualified participant or owner evidence
   ↓
maker checker binding for Workflow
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

WA72-04 (NotRun): A journal draft changes after a reviewer vote and their authority is later revoked. Expected: Prior approval cannot authorize altered command or new authority revision. Preserve approval evidence and require current authority.


---



### Revision 72: Maker Checker Binding For Workflow

**Planned; NotRun.** `src/approvals/controls/maker_checker_binding.rs` is absent from `2187ba166dcc`; see [WORKFLOW-DESIGN.md](../../../WORKFLOW-DESIGN.md), pinned blob `e7c14bee03a3e730b84b5ff8c4a6ad4d7d3ad7d3`, line 950.

Verify maker and checker are eligible distinct canonical principals under current Security policy; no mutable-role inference.

Acceptance: WA72-04 (NotRun): A journal draft changes after a reviewer vote and their authority is later revoked. Expected: Prior approval cannot authorize altered command or new authority revision. Preserve approval evidence and require current authority.

**File-specific proposed acceptance (NotRun):** Mock maker M1 and checker M1 share same opaque actor reference, while second record has checker absent; distinguish identical from missing and no approval or permission.

Original acceptance trace: `WA72-04`. This is design qualification only; execution and owner acceptance remain NotRun.
