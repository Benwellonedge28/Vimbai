<!-- Catalogue costing result binding contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the costing result binding contract for Catalogue `pricing/simulation`. The planned target `src/pricing/simulation/costing_result_binding.rs` appears in the pinned master at source line 953.

# Does not own

This file does not own Inventory stock/movements, settlement, Procurement awards, legal compliance, accounting recognition, Ledger posting or access grants; no live communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Use typed approved pricing rules and declared currency; no arbitrary executable pricing expressions. Pin price/term snapshot at quote acceptance. An advertised or simulated price is not an issued invoice or payment; expiry and new editions are explicit. Pin costing result binding to qualified source basis, exact currency and edition. Retain old receipts/prices and distinguish estimates, accepted values and posting

# Integration

~~~text
approved price rules and exact qualified context
   ↓
Catalogue costing result binding contract
   ↓
versioned quote and price evaluation
~~~

# Scalability

No semantic limit is imposed on eligible costing result binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect

# Errors

Return `PriceAmbiguous`, `QuoteExpired`, `ConditionUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved

# Serialization

Version `QuoteId`, `OfferingEdition`, `RuleEdition`, `PriceListId`, `Currency`, `ExactValue`, `EligibilityContext`, `ValidUntil`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ

# Testing

**Proposed; NotRun.** Rev176 named scenario (NotRun): An accepted quote is USD 10 at R1. A new USD 12 list edition does not rewrite the accepted amount; separately re-quoted terms require deliberate owner approval. Exercise the archived costing result binding invariant under that exact scoped evidence; check unknown and wrong-scope proof independently and record no dependent effect
