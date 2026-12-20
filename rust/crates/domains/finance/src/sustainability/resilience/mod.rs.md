<!-- Src Sustainability Resilience composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src sustainability resilience module surface and declared child composition, including `emergency_resources.rs`, `expenditure_shock.rs`, `financing_disruption.rs`, `income_disruption.rs`, `recovery_capacity.rs`. The pinned owner design declares `src/sustainability/resilience/mod.rs` at line 1180.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Commercial and nonfinancial assumptions remain versioned and explainable. Never synthesize rates or reinterpret an advisory decision as recognized value or regulatory approval. Expose only the mapped local interfaces: `emergency_resources.rs`, `expenditure_shock.rs`, `financing_disruption.rs`, `income_disruption.rs`, `recovery_capacity.rs`. Importing the module makes no provider call and records no financial effect. Keep the previously verified interfaces `emergency_resources.rs`, `expenditure_shock.rs`, `financing_disruption.rs`, `income_disruption.rs`, `recovery_capacity.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
dated cash-flow assumptions and qualified reference observations
   ↓
Src Sustainability Resilience composition boundary
   ↓
decision review, never an execution adapter
~~~

# Scalability

No semantic limit is imposed on eligible sustainability / resilience module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AssumptionsIncomplete`, `FundingUnverified`, `ReviewRequired`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `case_revision`, `valuation_basis`, `assumption_ref`, `risk_status`, `as_of`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Two cases share a projected net value but only one includes full costs; the incomplete case stays provisional and is not ranked as equivalent. Exercise the composition with the verified neighboring interfaces `emergency_resources.rs`, `expenditure_shock.rs`, `financing_disruption.rs`, `income_disruption.rs`, `recovery_capacity.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
