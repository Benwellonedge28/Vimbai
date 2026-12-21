<!-- Src Measurement Profiles module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named measurement profiles module interfaces, including `basis_reconciliation.rs`, `financial_basis.rs`, `management_basis.rs`, `personal_basis.rs`, `regulatory_basis.rs`, `tax_basis.rs`. The pinned owner design declares `src/measurement_profiles/mod.rs` at line 712.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Expose the declared sibling contracts (`basis_reconciliation`, `financial_basis`, `management_basis`, `personal_basis`, `regulatory_basis`, `tax_basis`) under one family boundary. Loading this module changes no business state; effects belong to the individual command contracts. Scope every reference to its record owner and the applicable organization, Book and tenant. Historical editions and legacy responses remain reproducible; contemporary qualified results require applicable evidence. Expose each previously verified child interface only in its declared role: `basis_reconciliation.rs`, `financial_basis.rs`, `management_basis.rs`, `personal_basis.rs`, `regulatory_basis.rs`, `tax_basis.rs`. Importing the group dispatches no work.

# Integration

~~~text
Approved basis-specific policy and results
   ↓
Src Measurement Profiles module boundary
   ↓
Liability measurement views
~~~

# Scalability

No semantic limit is imposed on valid measurement profiles records. Apply caller/owner resource policy with explicit continuation, unavailable capacity or incomplete coverage; do not report a truncated result as definitive.

# Determinism

Pin source revisions and effective time, and order by terms revision, contractual due date, then stable component/line ID. Ignore incidental wall-clock arrival order. Do not reinterpret past decisions after a correction.

# Resource safety

Use safe Rust. Stream by bounded schedule windows and persist versioned cursor without locking external Calculations or FX calls.

# Errors

Use typed outcomes for UnsupportedConvention / MissingRate / IncompleteSchedule / BasisMismatch. Do not map unknown, unauthorized or missing evidence to a successful no-op. Preserve durable evidence of an attempted transition.

# Serialization

Version the boundary fields `basis_id`, `valuation_at`, `rule_version`, `amount`, `unit`, `receipt_ref`. Preserve stable scoped IDs, explicit unit and exact amounts where present; keep absent, null, redacted, unknown and zero distinct where the declared source schema supports them.

# Testing

**Proposed; NotRun.** Schedules and precise currency exposures (NotRun). Test a USD1,000 term loan whose approved principal installments are USD150, USD250 and USD600 on irregular dates. Preserve terms, their exact sum and prior editions; legacy monthly Treasury response remains unchanged. Add ZWG500: report separate denominated exposures without approved FX. A qualified reporting-currency conversion may use only a valid explicit rate/basis; missing or stale returns unavailable, not 1. In a synthetic composition fixture, import each previously qualified child (`basis_reconciliation.rs`, `financial_basis.rs`, `management_basis.rs`, `personal_basis.rs`, `regulatory_basis.rs`, `tax_basis.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
