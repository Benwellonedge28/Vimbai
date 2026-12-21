# Ownership

This file owns the evaluation module surface contract for Alerts `evaluation`. The planned target `src/evaluation/mod.rs` appears in the [pinned master](../../ALERTS-DESIGN.md) at source line 759.

Exact owning design pin: [rust/crates/platform/alerts/ALERTS-DESIGN.md:759](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/alerts/ALERTS-DESIGN.md#L759).

# Does not own

This file does not own event transport, notification delivery, workflow action dispatch, accounting, or financial remediation.

# Invariants

Evaluate typed predicates over frozen scoped evidence. Missing input, verified zero and rule false are distinct; alert severity does not prove loss, admission or fraud. Expose the mapped local interfaces: `evaluation_context.rs`, `evaluation_receipt.rs`, `evaluation_request.rs`, `evaluation_result.rs`, `execution/`, `explanation/`, `selection/`, `state/`. Importing does not call a provider, dispatch delivery or apply effects.

**File-specific invariant:** Evaluation facade declares local input, rule context, evidence and execution interface types. Importing is inert; a missing required source observation cannot become a false or successful owner result. Direct owner-local child contracts: `evaluation_context.rs.md`, `evaluation_receipt.rs.md`, `evaluation_request.rs.md`, `evaluation_result.rs.md`, `execution/mod.rs.md`, `explanation/mod.rs.md`, `selection/mod.rs.md`, `state/mod.rs.md`.

# Integration

```text
qualified domain observations and approved rule editions
   ↓
evaluation module surface
   ↓
alert occurrence admission
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible evaluation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** Toy evaluation descriptor E1 has complete frozen inputs and E2 lacks a required input. Facade preserves both and E2 Unknown, no evaluation or alert action performed.

Original acceptance trace: `rust/crates/platform/alerts/ALERTS-ACCEPTANCE-169.md#a01`. This is design qualification only; execution and owner acceptance remain NotRun.
