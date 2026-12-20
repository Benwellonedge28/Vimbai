<!-- Src Cash Flow Terms interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `cash_flow_definition.rs`, `fixed_rate.rs`, `floating_rate.rs`, `schedule_definition.rs`, `variable_rate.rs`. The pinned owner design declares `src/cash_flow_terms/mod.rs` at line 674.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `cash_flow_definition`, `contingent_payment`, `coupon_terms`, `deferred_payment`, `distribution_terms`, `dividend_terms`, `fee_terms`, `fixed_rate`, `floating_rate`, `index_linked`, `payment_in_kind`, `payment_terms`, `principal_terms`, `schedule_definition`, `step_down`, `step_up`, `variable_rate`. Resolve individual prerequisite evidence before qualified interpretation. Preserve exact definition scope and source edition. Quoted price, terms, actual position, contractual payment, confirmed settlement and Ledger posting remain independent. Verify the declared composition of these previously qualified child contracts: `cash_flow_definition.rs`, `fixed_rate.rs`, `floating_rate.rs`, `schedule_definition.rs`, `variable_rate.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Approved contract and Calendar terms
   ↓
Src Cash Flow Terms interface composition
   ↓
Contractual cashflow schedule inputs
~~~

# Scalability

No semantic limit is imposed on valid cash flow terms records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin terms/schema edition, scope and temporal basis. Order by contract edition, payment role and exact dated leg order. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use checked Common arithmetic and approved Calendar references; preserve mismatched or unavailable owner terms explicitly.

# Errors

Use typed UnsupportedConvention / MissingTerms / CurrencyMismatch / ConditionUnconfirmed outcomes. Keep existing qualified definition and evidence unchanged when admission fails.

# Serialization

Version boundary fields `leg_ref`, `quantity_or_amount`, `currency`, `period`, `condition`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Exact terms without financial effects (NotRun). A floating-rate issue has exact USD1,000 face amount, authorized index+edition, quarterly reset and explicit day-count basis. With index evidence unavailable, leave rate observation unavailable, not fixed or zero. A contracted USD30 coupon is due/eligible only under approved terms, not paid or posted. A separate notional figure must not substitute face principal or custody. For this module, compare closure over `cash_flow_definition.rs`, `fixed_rate.rs`, `floating_rate.rs`, `schedule_definition.rs`, `variable_rate.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
