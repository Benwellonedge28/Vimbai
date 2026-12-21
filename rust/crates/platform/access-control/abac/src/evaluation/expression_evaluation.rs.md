# Ownership

This file owns expression evaluation for ABAC.

Exact owning design pin: [rust/crates/platform/access-control/ACCESS-CONTROL-DESIGN.md:1000](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/access-control/ACCESS-CONTROL-DESIGN.md#L1000).

# Does not own

This file does not own authentication, tenancy membership, independent approval authority or final execution.

# Invariants

Planned module; absent at the pin. ACCESS-CONTROL-DESIGN.md line 1000 specifies src/evaluation/expression_evaluation.rs.

Required behavior: Use bounded evaluation with checked steps; exhaustion stays indeterminate, no broad compatibility fallback.

**File-specific invariant:** An incomplete owner evaluation result is not an authority decision; when a configured work budget is exhausted preserve unknown or blocked status and do not release protected evidence or infer permission. No final policy or action belongs to this module.

# Integration

```text
typed evidence and qualified request scope
   ↓
expression evaluation for ABAC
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



### Revision 74: Expression Evaluation For Abac

**Planned; NotRun.** `src/evaluation/expression_evaluation.rs` is absent from `2187ba166dcc`; see [ACCESS-CONTROL-DESIGN.md](../../../ACCESS-CONTROL-DESIGN.md), pinned blob `06f06ecde6dd5876c8ed156ad322125b439cf7aa`, line 1000.

Use bounded evaluation with checked steps; exhaustion stays indeterminate, no broad compatibility fallback.

Acceptance: IA74-16 (NotRun): An authorization evaluator loses a required provider or runs out of configured evaluation budget. Expected: Report typed unknown or blocked; authoritative final policy must not infer permit. Preserve diagnosable scoped reason.

**File-specific proposed acceptance (NotRun):** Synthetic evaluator stub returns BudgetExceeded with no protected data after one toy metadata record; consume only the opaque status and confirm result is unresolved, no permit record or protected effect exists and prior read-only catalogue remains unchanged.

Original acceptance trace: `IA74-16`. This is design qualification only; execution and owner acceptance remain NotRun.
