<!-- Src Recoverability interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `cash_generating_unit_reference.rs`, `fair_value_less_disposal_costs.rs`, `net_realisable_value.rs`, `recoverability_evidence.rs`, `recoverable_amount.rs`, `value_in_use.rs`. The pinned owner design declares `src/recoverability/mod.rs` at line 907.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Apply the basis appropriate to the unit of account. These are financial records only: no biological methods, operational control or extraction guidance. Avoid conflating market quote, carrying amount and recoverability. Expose only the mapped local interfaces: `cash_generating_unit_reference.rs`, `fair_value_less_disposal_costs.rs`, `net_realisable_value.rs`, `recoverability_comparison.rs`, `recoverability_evidence.rs`, `recoverable_amount.rs`, `value_in_use.rs`. Importing the module makes no provider call and records no financial effect. Verify the declared composition of these previously qualified child contracts: `cash_generating_unit_reference.rs`, `fair_value_less_disposal_costs.rs`, `net_realisable_value.rs`, `recoverability_evidence.rs`, `recoverable_amount.rs`, `value_in_use.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified business records and financial model assumptions
   ↓
Src Recoverability interface composition
   ↓
asset measurement review
~~~

# Scalability

No semantic limit is imposed on eligible recoverability module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnsupportedAssetBasis`, `UnqualifiedCondition`, `AmountIncomparable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `asset_class`, `measurement_basis`, `condition_evidence_ref`, `as_of`, `exact_money`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A tagged stock classification and an asset quote refer to different units. Reject carryover and keep the existing measurement rather than converting without a qualified basis. For this module, compare closure over `cash_generating_unit_reference.rs`, `fair_value_less_disposal_costs.rs`, `net_realisable_value.rs`, `recoverability_evidence.rs`, `recoverable_amount.rs`, `value_in_use.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
