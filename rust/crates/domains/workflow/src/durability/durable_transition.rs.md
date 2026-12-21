# Ownership

This file owns durable transition for Workflow.

Exact owning design pin: [rust/crates/domains/workflow/WORKFLOW-DESIGN.md:2118](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/workflow/WORKFLOW-DESIGN.md#L2118).

# Does not own

This file does not own native scheduling infrastructure, credential issuance, financial posting or an external owner effect.

# Invariants

Planned module; absent at the pin. WORKFLOW-DESIGN.md line 2118 specifies src/durability/durable_transition.rs.

Required behavior: Commit state transition and dispatch intent once in shared authority, preserving exact outcome on interruption.

**File-specific invariant:** Recorded transition descriptor cites source state revision and independent durability receipt reference; label alone does not prove commit. This is inert proposed record metadata, not an actual operation or source migration.

# Integration

```text
authorised process definition and qualified participant or owner evidence
   ↓
durable transition for Workflow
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

WA72-01 (NotRun): A worker loses the reply after a qualified owner committed one action. Expected: Original operation lookup returns one receipt and one completion. Unavailable lookup remains unknown; never redrive under a fresh operation ID.


---



### Revision 72: Durable Transition For Workflow

**Planned; NotRun.** `src/durability/durable_transition.rs` is absent from `2187ba166dcc`; see [WORKFLOW-DESIGN.md](../../WORKFLOW-DESIGN.md), pinned blob `e7c14bee03a3e730b84b5ff8c4a6ad4d7d3ad7d3`, line 2118.

Commit state transition and dispatch intent once in shared authority, preserving exact outcome on interruption.

Acceptance: WA72-01 (NotRun): A worker loses the reply after a qualified owner committed one action. Expected: Original operation lookup returns one receipt and one completion. Unavailable lookup remains unknown; never redrive under a fresh operation ID.

**File-specific proposed acceptance (NotRun):** T1 recorded label complete with receipt absent, T2 has separate receipt ref. Preserve distinct evidence context.

Original acceptance trace: `WA72-01`. This is design qualification only; execution and owner acceptance remain NotRun.
