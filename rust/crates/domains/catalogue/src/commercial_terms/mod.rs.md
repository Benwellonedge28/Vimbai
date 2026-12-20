<!-- Src Commercial Terms interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `barter_specification.rs`, `cancellation_condition.rs`, `commercial_restriction.rs`, `delivery_condition.rs`, `donation_condition.rs`, `eligibility_condition.rs`, `fulfilment_condition.rs`, `lead_time.rs`, `licensing_condition.rs`, `maximum_quantity.rs`, `minimum_quantity.rs`, `negotiation_condition.rs`, `payment_terms_reference.rs`, `quantity_increment.rs`, `quotation_requirement.rs`, `return_policy_reference.rs`, `terms_definition.rs`, `terms_validation.rs`. The pinned owner design declares `src/commercial_terms/mod.rs` at line 587.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Use typed approved pricing rules and declared currency; no arbitrary executable pricing expressions. Pin price/term snapshot at quote acceptance. An advertised or simulated price is not an issued invoice or payment; expiry and new editions are explicit. Expose these mapped children: `barter_specification.rs`, `cancellation_condition.rs`, `commercial_restriction.rs`, `delivery_condition.rs`, `donation_condition.rs`, `eligibility_condition.rs`, `fulfilment_condition.rs`, `lead_time.rs`, `licensing_condition.rs`, `maximum_quantity.rs`, `minimum_quantity.rs`, `negotiation_condition.rs`, `payment_terms_reference.rs`, `quantity_increment.rs`, `quotation_requirement.rs`, `return_policy_reference.rs`, `terms_definition.rs`, `terms_validation.rs`. Module load is inert and cannot alter stock, offer or approval. Verify the declared composition of these previously qualified child contracts: `barter_specification.rs`, `cancellation_condition.rs`, `commercial_restriction.rs`, `delivery_condition.rs`, `donation_condition.rs`, `eligibility_condition.rs`, `fulfilment_condition.rs`, `lead_time.rs`, `licensing_condition.rs`, `maximum_quantity.rs`, `minimum_quantity.rs`, `negotiation_condition.rs`, `payment_terms_reference.rs`, `quantity_increment.rs`, `quotation_requirement.rs`, `return_policy_reference.rs`, `terms_definition.rs`, `terms_validation.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved price rules and exact qualified context
   ↓
Src Commercial Terms interface composition
   ↓
versioned quote and price evaluation
~~~

# Scalability

No semantic limit is imposed on eligible commercial terms module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `PriceAmbiguous`, `QuoteExpired`, `ConditionUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `QuoteId`, `OfferingEdition`, `RuleEdition`, `PriceListId`, `Currency`, `ExactValue`, `EligibilityContext`, `ValidUntil`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An accepted quote is USD 10 at R1. A new USD 12 list edition does not rewrite the accepted amount; separately re-quoted terms require deliberate owner approval. For this module, compare closure over `barter_specification.rs`, `cancellation_condition.rs`, `commercial_restriction.rs`, `delivery_condition.rs`, `donation_condition.rs`, `eligibility_condition.rs`, `fulfilment_condition.rs`, `lead_time.rs`, `licensing_condition.rs`, `maximum_quantity.rs`, `minimum_quantity.rs`, `negotiation_condition.rs`, `payment_terms_reference.rs`, `quantity_increment.rs`, `quotation_requirement.rs`, `return_policy_reference.rs`, `terms_definition.rs`, `terms_validation.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
