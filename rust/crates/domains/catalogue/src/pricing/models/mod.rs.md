<!-- Src Pricing Models module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named models module interfaces, including `composite.rs`, `distance_based.rs`, `fixed.rs`, `free.rs`, `graduated.rs`, `milestone.rs`, `negotiated.rs`, `open_price.rs`, `per_unit.rs`, `pricing_model.rs`, `recurring.rs`, `time_based.rs`, `usage_based.rs`, `volume.rs`. The pinned owner design declares `src/pricing/models/mod.rs` at line 875.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Use typed approved pricing rules and declared currency; no arbitrary executable pricing expressions. Pin price/term snapshot at quote acceptance. An advertised or simulated price is not an issued invoice or payment; expiry and new editions are explicit. Expose these mapped children: `composite.rs`, `distance_based.rs`, `fixed.rs`, `free.rs`, `graduated.rs`, `milestone.rs`, `negotiated.rs`, `open_price.rs`, `per_unit.rs`, `pricing_model.rs`, `recurring.rs`, `time_based.rs`, `usage_based.rs`, `volume.rs`. Module load is inert and cannot alter stock, offer or approval. Expose each previously verified child interface only in its declared role: `composite.rs`, `distance_based.rs`, `fixed.rs`, `free.rs`, `graduated.rs`, `milestone.rs`, `negotiated.rs`, `open_price.rs`, `per_unit.rs`, `pricing_model.rs`, `recurring.rs`, `time_based.rs`, `usage_based.rs`, `volume.rs`. Importing the group dispatches no work.

# Integration

~~~text
approved price rules and exact qualified context
   ↓
Src Pricing Models module boundary
   ↓
versioned quote and price evaluation
~~~

# Scalability

No semantic limit is imposed on eligible pricing / models module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `PriceAmbiguous`, `QuoteExpired`, `ConditionUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `QuoteId`, `OfferingEdition`, `RuleEdition`, `PriceListId`, `Currency`, `ExactValue`, `EligibilityContext`, `ValidUntil`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An accepted quote is USD 10 at R1. A new USD 12 list edition does not rewrite the accepted amount; separately re-quoted terms require deliberate owner approval. In a synthetic composition fixture, import each previously qualified child (`composite.rs`, `distance_based.rs`, `fixed.rs`, `free.rs`, `graduated.rs`, `milestone.rs`, `negotiated.rs`, `open_price.rs`, `per_unit.rs`, `pricing_model.rs`, `recurring.rs`, `time_based.rs`, `usage_based.rs`, `volume.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
