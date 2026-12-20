<!-- Maintenance financial reference verification contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the financial reference verification contract for Maintenance `verification`. The planned target `src/verification/financial_reference_verification.rs` appears in the pinned master at source line 3340.

# Does not own

This file does not own equipment actuation, asset title, stock authority, financial recognition, posting or supplier settlement; no live dispatch, equipment or vehicle control, hazardous procedures or financial effect.

# Invariants

Fixtures test record state and evidence only, not equipment operation or control. Instrument bounded processing and preserve no-effect conditions. For financial reference verification, carry verification data with immutable identity, effective scope and version. Evidence from each owner advances only its own outcome.

# Integration

~~~text
isolated safe synthetic records
   ↓
Maintenance financial reference verification contract
   ↓
maintenance compatibility and fixture review
~~~

# Scalability

No semantic limit is imposed on eligible financial reference verification work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `FixtureUnavailable`, `NotRun`, `SafetyEvidenceMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `fixture_id`, `expected_stage`, `observed_owner_ref`, `status_kind`, `budget_profile`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Run approved synthetic tests with a failed inspection after completed repair; authorized release stays blocked on every configured backend until the exact evidence exists. Verify the financial reference verification result tracks its own scoped evidence; an unavailable owner result stays unresolved.
