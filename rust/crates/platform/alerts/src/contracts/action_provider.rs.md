# Ownership

This file owns the action provider contract for Alerts `contracts`. The planned target `src/contracts/action_provider.rs` appears in the [pinned master](../../ALERTS-DESIGN.md) at source line 385.

Exact owning design pin: [rust/crates/platform/alerts/ALERTS-DESIGN.md:385](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/alerts/ALERTS-DESIGN.md#L385).

# Does not own

This file does not own event transport, notification delivery, workflow action dispatch, accounting, or financial remediation.

# Invariants

Evaluate typed predicates over frozen scoped evidence. Missing input, verified zero and rule false are distinct; alert severity does not prove loss, admission or fraud. For action provider, use registered scope and independently approved destination with current authority. A user-supplied string cannot widen audience or activate execution.

**File-specific invariant:** Action provider interface accepts only explicitly declared original request and qualified current owner result. Missing matching owner outcome cannot qualify execution.

# Integration

```text
qualified domain observations and approved rule editions
   ↓
action provider
   ↓
alert occurrence admission
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible action provider work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ObservationUnknown`, `RuleUnqualified`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `observation_id`, `rule_edition`, `resource_scope`, `trigger_kind`, `severity`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [A01](../../ALERTS-ACCEPTANCE-169.md#a01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Stub provider report references a different request ID than alert action X. Report mismatch and X unresolved; no external command.

Original acceptance trace: `rust/crates/platform/alerts/ALERTS-ACCEPTANCE-169.md#a01`. This is design qualification only; execution and owner acceptance remain NotRun.
