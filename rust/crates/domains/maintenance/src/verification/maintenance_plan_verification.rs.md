<!-- Maintenance Plan Verification evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the maintenance plan verification contract for Maintenance `verification`. The pinned owner design declares `src/verification/maintenance_plan_verification.rs` at line 3334.

# Does not own

This file does not own equipment actuation, asset title, stock authority, financial recognition, posting or supplier settlement.

# Invariants

Fixtures test record state and evidence only, not equipment operation or control. Instrument bounded processing and preserve no-effect conditions. For maintenance plan verification, preserve exact asset or work-order scope and evidence edition. Administrative records do not control equipment; an unresolved inspection or quality finding remains open.

# Integration

~~~text
isolated safe synthetic records
   ↓
Maintenance Plan Verification evidence boundary
   ↓
maintenance compatibility and fixture review
~~~

# Scalability

No semantic limit is imposed on eligible maintenance plan verification work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `FixtureUnavailable`, `NotRun`, `SafetyEvidenceMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `fixture_id`, `expected_stage`, `observed_owner_ref`, `status_kind`, `budget_profile`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** **NotRun.** Run approved synthetic tests with a failed inspection after completed repair; authorized release stays blocked on every configured backend until the exact evidence exists. At the maintenance plan verification boundary, make the original observation incomplete while retaining the prior qualified record. Verify: For maintenance plan verification, preserve exact asset or work-order scope and evidence edition. Compare source result, not an inferred write.
