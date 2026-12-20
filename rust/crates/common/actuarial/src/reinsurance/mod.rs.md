<!-- Src Reinsurance interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `aggregate_excess.rs`, `catastrophe_layer.rs`, `ceded_risk.rs`, `excess_of_loss.rs`, `expected_recovery.rs`, `quota_share.rs`, `reinstatement_arithmetic.rs`, `reinsurance_terms_reference.rs`, `reinsurance_validation.rs`, `retained_loss_distribution.rs`, `retained_risk.rs`, `stop_loss.rs`, `surplus_share.rs`. The pinned owner design declares `src/reinsurance/mod.rs` at line 792.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `aggregate_excess`, `catastrophe_layer`, `ceded_risk`, `excess_of_loss`, `expected_recovery`, `quota_share`, `reinstatement_arithmetic`, `reinsurance_terms_reference`, `reinsurance_validation`, `retained_loss_distribution`, `retained_risk`, `stop_loss`, `surplus_share`. Resolve individual prerequisite evidence before qualified interpretation. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings. Verify the declared composition of these previously qualified child contracts: `aggregate_excess.rs`, `catastrophe_layer.rs`, `ceded_risk.rs`, `excess_of_loss.rs`, `expected_recovery.rs`, `quota_share.rs`, `reinstatement_arithmetic.rs`, `reinsurance_terms_reference.rs`, `reinsurance_validation.rs`, `retained_loss_distribution.rs`, `retained_risk.rs`, `stop_loss.rs`, `surplus_share.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Approved treaty terms and aggregate expected losses
   ↓
Src Reinsurance interface composition
   ↓
Financial ceded/retained arithmetic
~~~

# Scalability

No semantic limit is imposed on valid reinsurance records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by qualified dataset, period, development stage and stable aggregate cell. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Protect approved aggregates and use bounded numeric resources, no independently inferred operational cause.

# Errors

Use typed MissingExposure / IncompatibleTriangle / Undefined / UnsupportedModel outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `treaty_ref`, `layer_ref`, `period`, `amount_currency`, `qualification`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Claims triangle and exact conservation (NotRun). With old cohort eligible cumulative reported values USD100 then USD125, a qualified link ratio is 1.25 for that cohort. A newer origin lacks an observed development cell; do not use zero or claim it has matured. Split a compatible synthetic USD100 modelled loss into USD30 ceded and USD70 retained under approved assumptions. This says nothing about whether USD30 was accepted or received. For this module, compare closure over `aggregate_excess.rs`, `catastrophe_layer.rs`, `ceded_risk.rs`, `excess_of_loss.rs`, `expected_recovery.rs`, `quota_share.rs`, `reinstatement_arithmetic.rs`, `reinsurance_terms_reference.rs`, `reinsurance_validation.rs`, `retained_loss_distribution.rs`, `retained_risk.rs`, `stop_loss.rs`, `surplus_share.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
