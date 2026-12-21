# Ownership

This file owns the severity module surface contract for Alerts `severity`. The planned target `src/severity/mod.rs` appears in the [pinned master](../../ALERTS-DESIGN.md) at source line 493.

Exact planned location: [pinned master](../../ALERTS-DESIGN.md) line 482; design only, not implementation or execution evidence.

# Does not own

This file does not own event transport, notification delivery, workflow action dispatch, accounting, or financial remediation.

# Invariants

Evaluate typed predicates over frozen scoped evidence. Missing input, verified zero and rule false are distinct; alert severity does not prove loss, admission or fraud. Expose the mapped local interfaces: `assignment_priority.rs`, `deadline_priority.rs`, `escalation_priority.rs`, `fairness_binding.rs`, `impact_binding.rs`, `priority_definition.rs`, `priority_policy.rs`, `priority_resolution.rs`, `severity_definition.rs`, `severity_evidence.rs`, `severity_policy.rs`, `severity_registry.rs`, `severity_resolution.rs`, `severity_transition.rs`, `starvation_prevention.rs`, `urgency_binding.rs`. Importing does not call a provider, dispatch delivery or apply effects.

Reconciliation rule: Severity facade retains original classification edition and distinguishes unknown from observed severity. Exact direct child contracts: `impact_binding.rs`, `severity_definition.rs`, `severity_evidence.rs`, `severity_policy.rs`, `severity_registry.rs`, `severity_resolution.rs`, `severity_transition.rs`, `urgency_binding.rs`.

# Integration

```text
qualified domain observations and approved rule editions
   ↓
severity module surface
   ↓
alert occurrence admission
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible severity module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ObservationUnknown`, `RuleUnqualified`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `observation_id`, `rule_edition`, `resource_scope`, `trigger_kind`, `severity`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Alert R1 observed severity low, R2 missing category; do not treat missing as low.

Apply [A01](../../ALERTS-ACCEPTANCE-169.md#a01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
