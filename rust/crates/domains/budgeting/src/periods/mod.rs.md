<!-- Src Periods composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src periods module surface and declared child composition, including `budget_period.rs`, `calendar_reference.rs`, `cumulative_period.rs`, `custom_period.rs`, `fiscal_period_reference.rs`, `overlapping_period.rs`, `partial_period.rs`, `period_alignment.rs`, `period_boundary.rs`, `period_distribution.rs`, `period_mapping.rs`, `period_validation.rs`, `planning_horizon.rs`. The pinned owner design declares `src/periods/mod.rs` at line 527.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Line identity uses stable qualified dimensions, not account label alone. Draft, approved and operative versions are distinct. Exact zero is a permissible planned value and differs from absent or invalid; publish no version before scope and required approvals qualify. Expose declared child interfaces: `budget_period.rs`, `calendar_reference.rs`, `cumulative_period.rs`, `custom_period.rs`, `fiscal_period_reference.rs`, `overlapping_period.rs`, `partial_period.rs`, `period_alignment.rs`, `period_boundary.rs`, `period_distribution.rs`, `period_mapping.rs`, `period_validation.rs`, `planning_horizon.rs`. Importing them does not authorize a mutation. Keep the previously verified interfaces `budget_period.rs`, `calendar_reference.rs`, `cumulative_period.rs`, `custom_period.rs`, `fiscal_period_reference.rs`, `overlapping_period.rs`, `partial_period.rs`, `period_alignment.rs`, `period_boundary.rs`, `period_distribution.rs`, `period_mapping.rs`, `period_validation.rs`, `planning_horizon.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
qualified planning requests and approved fiscal/Book references
   ↓
Src Periods composition boundary
   ↓
versioned budget definitions and readers
~~~

# Scalability

No semantic limit is imposed on eligible periods module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `InvalidScope`, `ApprovalMissing`, `VersionConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `BudgetId`, `LineId`, `Scope`, `Edition`, `Currency`, `Period`, `DimensionKeys`, `ApprovalRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Two lines share an account but use different department IDs. Both remain retrievable and a USD 0.00 line stays explicit after an approved revision. Exercise the composition with the verified neighboring interfaces `budget_period.rs`, `calendar_reference.rs`, `cumulative_period.rs`, `custom_period.rs`, `fiscal_period_reference.rs`, `overlapping_period.rs`, `partial_period.rs`, `period_alignment.rs`, `period_boundary.rs`, `period_distribution.rs`, `period_mapping.rs`, `period_validation.rs`, `planning_horizon.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
