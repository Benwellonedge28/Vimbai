<!-- Catalogue commercial restriction contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the commercial restriction contract for Catalogue `commercial_terms`. The planned target `src/commercial_terms/commercial_restriction.rs` appears in the pinned master at source line 599.

# Does not own

This file does not own Inventory stock/movements, settlement, Procurement awards, legal compliance, accounting recognition, Ledger posting or access grants; no live communications, procurement execution or stock/financial effects.

# Invariants

Use typed approved pricing rules and declared currency; no arbitrary executable pricing expressions. Pin price/term snapshot at quote acceptance. An advertised or simulated price is not an issued invoice or payment; expiry and new editions are explicit. Qualify commercial restriction using original lot/serial and recorded source decision. This is administrative evidence only, not safety certification or physical controls; unavailable evidence cannot clear a hold

# Integration

~~~text
approved price rules and exact qualified context
   ↓
Catalogue commercial restriction contract
   ↓
versioned quote and price evaluation
~~~

# Scalability

No semantic limit is imposed on eligible commercial restriction work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect

# Errors

Return `PriceAmbiguous`, `QuoteExpired`, `ConditionUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved

# Serialization

Version `QuoteId`, `OfferingEdition`, `RuleEdition`, `PriceListId`, `Currency`, `ExactValue`, `EligibilityContext`, `ValidUntil`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ

# Testing

**Proposed; NotRun.** Scenario anchor—not runtime evidence: An accepted quote is USD 10 at R1. A new USD 12 list edition does not rewrite the accepted amount; separately re-quoted terms require deliberate owner approval. Check the commercial restriction boundary against the named owner proof.
