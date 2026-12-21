# Ownership

This file owns the rules module surface contract for Alerts `rules`. The planned target `src/rules/mod.rs` appears in the [pinned master](../../ALERTS-DESIGN.md) at source line 526.

Exact repository placement verified against pinned master line 526; planned design only, not implementation evidence.

# Does not own

This file does not own event transport, notification delivery, workflow action dispatch, accounting, or financial remediation.

# Invariants

Evaluate typed predicates over frozen scoped evidence. Missing input, verified zero and rule false are distinct; alert severity does not prove loss, admission or fraud. Expose the mapped local interfaces: `configuration/`, `governance/`, `lifecycle/`, `rule.rs`, `rule_context.rs`, `rule_definition.rs`, `rule_registry.rs`, `rule_revision.rs`, `validation/`. Importing does not call a provider, dispatch delivery or apply effects.

Reconciliation rule: Expose rule edition descriptions independently of observations and evaluation results; importing the surface does not evaluate a rule.

# Integration

```text
qualified domain observations and approved rule editions
   ↓
rules module surface
   ↓
alert occurrence admission
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible rules module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ObservationUnknown`, `RuleUnqualified`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `observation_id`, `rule_edition`, `resource_scope`, `trigger_kind`, `severity`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two synthetic rule records with the same label but different editions remain distinct with no generated occurrence.

Apply [A01](../../ALERTS-ACCEPTANCE-169.md#a01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
