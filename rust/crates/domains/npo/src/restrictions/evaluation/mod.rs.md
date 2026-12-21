<!-- Src Restrictions Evaluation composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src restrictions evaluation module surface and declared child composition, including `condition_evaluation.rs`, `conflicting_conditions.rs`, `eligibility.rs`, `evaluation_explanation.rs`, `permitted_use.rs`, `prohibited_use.rs`, `restriction_precedence.rs`. The pinned owner design declares `src/restrictions/evaluation/mod.rs` at line 626.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Carry purpose, interval and available amount separately; eligibility, reservation, disbursement and release require independent proof. Never merge designated with donor-restricted funds. Expose the mapped local interfaces: `condition_evaluation.rs`, `conflicting_conditions.rs`, `eligibility.rs`, `evaluation_explanation.rs`, `permitted_use.rs`, `prohibited_use.rs`, `restriction_precedence.rs`. Merely importing the module performs no persistence, notification or payment. Keep the previously verified interfaces `condition_evaluation.rs`, `conflicting_conditions.rs`, `eligibility.rs`, `evaluation_explanation.rs`, `permitted_use.rs`, `prohibited_use.rs`, `restriction_precedence.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
approved grant terms, fund policy and verified records
   ↓
Src Restrictions Evaluation composition boundary
   ↓
grant stewardship and restricted budget reconciliation
~~~

# Scalability

No semantic limit is imposed on eligible restrictions / evaluation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `PurposeMismatch`, `RestrictionReleaseUnverified`, `InsufficientEligibleBalance`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `fund_id`, `restriction_edition`, `grant_ref`, `commitment_id`, `exact_money`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. USD100 verified restricted to programme A; USD70 committed leaves USD30 eligible. Concurrent independent USD40 request cannot be fully accepted; programme B sees none available. Exercise the composition with the verified neighboring interfaces `condition_evaluation.rs`, `conflicting_conditions.rs`, `eligibility.rs`, `evaluation_explanation.rs`, `permitted_use.rs`, `prohibited_use.rs`, `restriction_precedence.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
