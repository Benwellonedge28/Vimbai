# Ownership

This file owns dispatch for ABAC.

Exact owning design pin: [rust/crates/platform/access-control/ACCESS-CONTROL-DESIGN.md:839](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/access-control/ACCESS-CONTROL-DESIGN.md#L839).

# Does not own

This file does not own authentication, tenancy membership, independent approval authority or final execution.

# Invariants

Planned module; absent at the pin. ACCESS-CONTROL-DESIGN.md line 839 specifies src/operators/dispatch.rs.

Required behavior: Dispatch only fixed supported, budgeted deterministic operators with checked typed inputs; no arbitrary script evaluation.

**File-specific invariant:** An unsupported operator descriptor or incomplete owner result remains explicitly unsupported or indeterminate; no successful authority claim, protected data or execution effect follows from descriptor presence.

# Integration

```text
typed evidence and qualified request scope
   ↓
dispatch for ABAC
   ↓
authorised Security rule consumer
```

# Scalability

No semantic limit is imposed on qualified identities, grants, assertions or retained revisions. Page by stable scope and enforce explicit memory and work budgets.

# Determinism

Freeze scope, evidence cut, versions, owner evidence and stable ordering. Use exact amounts and versioned rounding or conversion policy.

# Resource safety

Safe Rust only. Use checked resources and bounded pages. Cancellation must preserve prior authoritative effects and their receipts.

# Errors

Distinguish validation, unauthorized scope, conflict, insufficient capacity, unsupported and unknown outcome. Do not expose protected details or infer success from missing evidence.

# Serialization

Version persisted or exchanged evidence. Bind scope, principal/subject identity, evidence type, revision and original operation reference. Do not serialize credentials; transient state has no independent wire format.

# Testing

IA74-16 (NotRun): An authorization evaluator loses a required provider or runs out of configured evaluation budget. Expected: Report typed unknown or blocked; authoritative final policy must not infer permit. Preserve diagnosable scoped reason.


---



### Revision 74: Dispatch For Abac

**Planned; NotRun.** `src/operators/dispatch.rs` is absent from `2187ba166dcc`; see [ACCESS-CONTROL-DESIGN.md](../../../ACCESS-CONTROL-DESIGN.md), pinned blob `06f06ecde6dd5876c8ed156ad322125b439cf7aa`, line 839.

Dispatch only fixed supported, budgeted deterministic operators with checked typed inputs; no arbitrary script evaluation.

Acceptance: IA74-16 (NotRun): An authorization evaluator loses a required provider or runs out of configured evaluation budget. Expected: Report typed unknown or blocked; authoritative final policy must not infer permit. Preserve diagnosable scoped reason.

**File-specific proposed acceptance (NotRun):** Toy descriptor catalogue includes label X but the independent evaluation-result stub reports Unsupported; check descriptive label is retained, no final permission claim appears, no protected information is returned and there are zero action calls.

Original acceptance trace: `IA74-16`. This is design qualification only; execution and owner acceptance remain NotRun.
