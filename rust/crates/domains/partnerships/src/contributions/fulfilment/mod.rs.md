<!-- Src Contributions Fulfilment composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src contributions fulfilment module surface and declared child composition, including `accounting_binding.rs`, `contribution_confirmation.rs`, `contribution_reconciliation.rs`, `partial_fulfilment.rs`, `valuation_binding.rs`. The pinned owner design declares `src/contributions/fulfilment/mod.rs` at line 711.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Booked capital, a promise, a drawing and a repayable loan must have distinct kinds and reconciliation paths; retirement does not collapse their balances. Expose the mapped local interfaces: `accounting_binding.rs`, `contribution_confirmation.rs`, `contribution_reconciliation.rs`, `partial_fulfilment.rs`, `settlement_evidence.rs`, `valuation_binding.rs`. Merely importing the module performs no persistence, notification or payment. Keep the previously verified interfaces `accounting_binding.rs`, `contribution_confirmation.rs`, `contribution_reconciliation.rs`, `partial_fulfilment.rs`, `valuation_binding.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
scoped partner commitment and verified contribution or drawing
   ↓
Src Contributions Fulfilment composition boundary
   ↓
partner capital reconciliation
~~~

# Scalability

No semantic limit is imposed on eligible contributions / fulfilment module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ContributionUnverified`, `CapitalMethodMismatch`, `UnknownBalance`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `partner_id`, `capital_method`, `commitment_ref`, `actual_effect_ref`, `exact_money`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. USD100 committed and USD60 received remain USD100 committed, USD60 proven and USD40 outstanding; a separate USD20 partner loan does not increase capital. Exercise the composition with the verified neighboring interfaces `accounting_binding.rs`, `contribution_confirmation.rs`, `contribution_reconciliation.rs`, `partial_fulfilment.rs`, `valuation_binding.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
