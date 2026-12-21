# Ownership

This file owns capability dispatch for Workflow.

Exact owning design pin: [rust/crates/domains/workflow/WORKFLOW-DESIGN.md:1203](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/workflow/WORKFLOW-DESIGN.md#L1203).

# Does not own

This file does not own native scheduling infrastructure, credential issuance, financial posting or an external owner effect.

# Invariants

Planned module; absent at the pin. WORKFLOW-DESIGN.md line 1203 specifies src/execution/dispatch/capability_dispatch.rs.

Required behavior: Validate requested authorized business capability and correlate receipt; transport success isn't domain outcome.

**File-specific invariant:** Historical dispatch record links exact requested capability edition and observed dispatch marker, distinct from owner result. This is inert proposed record metadata, not an actual operation or source migration.

# Integration

```text
authorised process definition and qualified participant or owner evidence
   ↓
capability dispatch for Workflow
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

WA72-05 (NotRun): An action returns HTTP 200 receipt of request but domain outcome is unconfirmed. Expected: Record Delivered/Pending, not applied or complete; obtain qualified receipt from owner before progressing.


---



### Revision 72: Capability Dispatch For Workflow

**Planned; NotRun.** `src/execution/dispatch/capability_dispatch.rs` is absent from `2187ba166dcc`; see [WORKFLOW-DESIGN.md](../../../WORKFLOW-DESIGN.md), pinned blob `e7c14bee03a3e730b84b5ff8c4a6ad4d7d3ad7d3`, line 1203.

Validate requested authorized business capability and correlate receipt; transport success isn't domain outcome.

Acceptance: WA72-05 (NotRun): An action returns HTTP 200 receipt of request but domain outcome is unconfirmed. Expected: Record Delivered/Pending, not applied or complete; obtain qualified receipt from owner before progressing.

**File-specific proposed acceptance (NotRun):** D1 dispatch label has no applied receipt; preserve dispatch observation and owner outcome unknown.

Original acceptance trace: `WA72-05`. This is design qualification only; execution and owner acceptance remain NotRun.
