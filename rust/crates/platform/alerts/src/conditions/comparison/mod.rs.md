# Ownership

This file owns the conditions / comparison module surface contract for Alerts `conditions/comparison`. The planned target `src/conditions/comparison/mod.rs` appears in the [pinned master](../../../ALERTS-DESIGN.md) at source line 604.

# Does not own

This file does not own event transport, notification delivery, workflow action dispatch, accounting, or financial remediation.

# Invariants

Evaluate typed predicates over frozen scoped evidence. Missing input, verified zero and rule false are distinct; alert severity does not prove loss, admission or fraud. Expose the mapped local interfaces: `comparison_evaluation.rs`, `comparison_operator.rs`, `equality.rs`, `inequality.rs`, `membership_comparison.rs`, `ordered_comparison.rs`, `unit_validation.rs`. Importing does not call a provider, dispatch delivery or apply effects.

Comparison operands must share a qualified basis and type before any truth result.

# Integration

```text
qualified domain observations and approved rule editions
   ↓
conditions / comparison module surface
   ↓
alert occurrence admission
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible conditions / comparison module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ObservationUnknown`, `RuleUnqualified`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `observation_id`, `rule_edition`, `resource_scope`, `trigger_kind`, `severity`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A money value compared with an untyped count produces unsupported comparison rather than a true result.

Apply [A01](../../../ALERTS-ACCEPTANCE-169.md#a01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
