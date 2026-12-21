# Ownership

This file owns reliability engineering / rcm public boundary in the Maintenance `reliability_engineering/rcm` namespace. It is the implementation contract for planned `src/reliability_engineering/rcm/mod.rs` at repository pin `2187ba166dcc30a77bdfd54f24547caff9a3f0cb`, not a runtime capability.

Exact repository placement verified against [pinned master](../../../MAINTENANCE-DESIGN.md) line 2105 for `rust/crates/domains/maintenance/src/reliability_engineering/rcm/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own generic models, physical instructions or approvals to operate. It does not change the baseline adapter, consumer or stored records.

# Invariants

Expose only agreed DTOs/read or submit ports from this namespace; keep backend selection and authority checks behind the boundary. Preserve sibling distinctions across `failure_consequences.rs`, `functional_requirements.rs`, `review.rs`, `strategy_selection.rs`, `task_applicability.rs`. A module import must not dispatch work or read stores. Scope every result to authorized tenant, Book and equipment where applicable; preserve the distinction between observed, proposed and qualified owner evidence.

Reconciliation rule: Keep ordinary office asset strategy-selection reference, reviewed function requirements, applicability and consequence records separate within a reader-only facade.

Exact direct planned child contracts: `failure_consequences.rs.md`, `functional_requirements.rs.md`, `review.rs.md`, `strategy_selection.rs.md`, `task_applicability.rs.md`.

# Integration

```text
reviewed civilian asset evidence and responsible analyst
   ↓
reliability engineering / rcm public boundary
   ↓
maintenance engineering record reader
```

# Scalability

No semantic limit is imposed on valid records. Use seek pagination or a bounded per-call batch budget; continuation stays on the same authorized snapshot and does not convert partial results to complete ones.

# Determinism

Pin editions and the as-of cutoff explicitly; canonicalize by analysis revision and stable related-object IDs rather than arrival order. Conflicting versions require explicit selection or rejection.

# Resource safety

Use safe Rust, checked arithmetic and caller-driven budgets; do not hold a store lock across external calls. Redact or omit unrelated evidence before crossing scopes. Cancellation after dispatch leaves an unresolved outcome until reconciled.

# Errors

Fail startup/registration on incompatible declared capability; optional absent provider is explicit Unsupported. A retry must not instantiate another owner or replay business effects.

# Serialization

Use a versioned representation carrying configuration, analysis type and revision, scoped evidence IDs and review state. Retain source identifiers and units without lossy coercion. Unknown schema majors fail closed; preserve prior published shapes via versioned adapters.

# Testing

File-specific proposed acceptance (NotRun): Facade reads one completed strategy review and one inapplicable task-document reference for office chairs; expect no derived schedule or changed action approval.

Case trace: [m122-h](../../../MAINTENANCE-ANALYTICS-AND-INTEGRATION-ACCEPTANCE-122.md#m122-h).

See [M122-H](../../../MAINTENANCE-ANALYTICS-AND-INTEGRATION-ACCEPTANCE-122.md#m122-h) (NotRun). Exercise public imports without a backend, then run the sibling acceptance cases using an explicit fake owner port.
