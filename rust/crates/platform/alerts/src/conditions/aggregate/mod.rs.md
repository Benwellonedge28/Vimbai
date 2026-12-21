# Ownership

This file owns the conditions / aggregate module surface contract for Alerts `conditions/aggregate`. The planned target `src/conditions/aggregate/mod.rs` appears in the [pinned master](../../../ALERTS-DESIGN.md) at source line 650.

Exact owning design pin: [rust/crates/platform/alerts/ALERTS-DESIGN.md:650](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/alerts/ALERTS-DESIGN.md#L650).

# Does not own

This file does not own event transport, notification delivery, workflow action dispatch, accounting, or financial remediation.

# Invariants

Evaluate typed predicates over frozen scoped evidence. Missing input, verified zero and rule false are distinct; alert severity does not prove loss, admission or fraud. Expose the mapped local interfaces: `aggregate_evaluation.rs`, `aggregate_reference.rs`, `average_condition.rs`, `count_condition.rs`, `rate_condition.rs`, `sum_condition.rs`. Importing does not call a provider, dispatch delivery or apply effects.

**File-specific invariant:** The inert aggregate facade enumerates exactly aggregate_evaluation.rs, aggregate_reference.rs, average_condition.rs, count_condition.rs, rate_condition.rs and sum_condition.rs. Five existing exact pinned companions are unchanged merged PR115 dependencies; their independent evidence distinguishes complete versus unknown coverage and verified zero versus undefined mean. Keep each result kind and its unit separate; no dispatch or effect. Direct owner-local child contracts: `aggregate_evaluation.rs.md`, `aggregate_reference.rs.md`, `average_condition.rs.md`, `count_condition.rs.md`, `rate_condition.rs.md`, `sum_condition.rs.md`.

# Integration

```text
qualified domain observations and approved rule editions
   ↓
conditions / aggregate module surface
   ↓
alert occurrence admission
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible conditions / aggregate module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ObservationUnknown`, `RuleUnqualified`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `observation_id`, `rule_edition`, `resource_scope`, `trigger_kind`, `severity`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [A01](../../../ALERTS-ACCEPTANCE-169.md#a01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Synthetic A=0, B=2 in a declared complete window: count 2, sum 2 in its unit, average 1; an incomplete same-window snapshot remains unqualified for any comparator. A complete empty window counts zero while mean remains undefined. No occurrence admission or action inferred.

Original acceptance trace: `rust/crates/platform/alerts/ALERTS-ACCEPTANCE-169.md#a01`. This is design qualification only; execution and owner acceptance remain NotRun.
