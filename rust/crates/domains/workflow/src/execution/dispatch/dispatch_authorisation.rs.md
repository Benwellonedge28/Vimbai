# Ownership

This file owns dispatch authorisation for Workflow.

Exact owning design pin: [rust/crates/domains/workflow/WORKFLOW-DESIGN.md:1202](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/workflow/WORKFLOW-DESIGN.md#L1202).

# Does not own

This file does not own native scheduling infrastructure, credential issuance, financial posting or an external owner effect.

# Invariants

Planned module; absent at the pin. WORKFLOW-DESIGN.md line 1202 specifies src/execution/dispatch/dispatch_authorisation.rs.

Required behavior: Re-evaluate current authorisation, maker-checker and expiry against exact command immediately before protected dispatch.

**File-specific invariant:** Dispatch-review evidence ties original operation and requested capability version to opaque independent review reference; mismatch is unqualified. Acceptance uses only inert synthetic records, never actual network, authority change, business effects or source migration.

# Integration

```text
authorised process definition and qualified participant or owner evidence
   ↓
dispatch authorisation for Workflow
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



### Revision 72: Dispatch Authorisation For Workflow

**Planned; NotRun.** `src/execution/dispatch/dispatch_authorisation.rs` is absent from `2187ba166dcc`; see [WORKFLOW-DESIGN.md](../../../WORKFLOW-DESIGN.md), pinned blob `e7c14bee03a3e730b84b5ff8c4a6ad4d7d3ad7d3`, line 1202.

Re-evaluate current authorisation, maker-checker and expiry against exact command immediately before protected dispatch.

Acceptance: WA72-04 (NotRun): A journal draft changes after a reviewer vote and their authority is later revoked. Expected: Prior approval cannot authorize altered command or new authority revision. Preserve approval evidence and require current authority.

**File-specific proposed acceptance (NotRun):** O1/v2 cites review D1/v1; report mismatch without dispatch or authority decision.

Original acceptance trace: `WA72-04`. This is design qualification only; execution and owner acceptance remain NotRun.
