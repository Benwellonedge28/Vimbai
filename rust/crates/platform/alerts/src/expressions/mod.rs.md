# Ownership

This file owns the expressions module surface contract for Alerts `expressions`. The planned target `src/expressions/mod.rs` appears in the [pinned master](../../ALERTS-DESIGN.md) at source line 695.

Exact repository placement verified against [pinned master](../../ALERTS-DESIGN.md) line 695 for `rust/crates/platform/alerts/src/expressions/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own event transport, notification delivery, workflow action dispatch, accounting, or financial remediation.

# Invariants

Evaluate typed predicates over frozen scoped evidence. Missing input, verified zero and rule false are distinct; alert severity does not prove loss, admission or fraud. Expose the mapped local interfaces: `expression.rs`, `expression_budget.rs`, `expression_compiler.rs`, `expression_evaluator.rs`, `expression_explanation.rs`, `expression_parser.rs`, `expression_schema.rs`, `expression_type_checker.rs`, `expression_validator.rs`, `expression_verification.rs`, `expression_version.rs`. Importing does not call a provider, dispatch delivery or apply effects.

Reconciliation rule: The future inert facade exposes exactly these declared child interface descriptors: expression.rs, expression_budget.rs, expression_compiler.rs, expression_evaluator.rs, expression_explanation.rs, expression_parser.rs, expression_schema.rs, expression_type_checker.rs, expression_validator.rs, expression_verification.rs, expression_version.rs. The expression catalogue exposes declaration, type, validation and evaluation-description categories without evaluating live data or triggering alerts. No import or enumeration performs an operation, grants rights or migrates active source.

Exact direct planned child contracts: `expression.rs.md`, `expression_budget.rs.md`, `expression_compiler.rs.md`, `expression_evaluator.rs.md`, `expression_explanation.rs.md`, `expression_parser.rs.md`, `expression_schema.rs.md`, `expression_type_checker.rs.md`, `expression_validator.rs.md`, `expression_verification.rs.md`, `expression_version.rs.md`.

# Integration

```text
qualified domain observations and approved rule editions
   ↓
expressions module surface
   ↓
alert occurrence admission
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible expressions module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ObservationUnknown`, `RuleUnqualified`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `observation_id`, `rule_edition`, `resource_scope`, `trigger_kind`, `severity`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): An invalid synthetic expression descriptor and a valid literal descriptor stay distinct; neither creates an alert.

Case trace: [a01](../../ALERTS-ACCEPTANCE-169.md#a01).

Apply [A01](../../ALERTS-ACCEPTANCE-169.md#a01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
