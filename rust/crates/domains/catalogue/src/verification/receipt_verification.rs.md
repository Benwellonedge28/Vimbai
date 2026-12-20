<!-- Catalogue receipt verification contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the receipt verification contract for Catalogue `verification`. The planned target `src/verification/receipt_verification.rs` appears in the pinned master at source line 2809.

# Does not own

This file does not own Inventory stock/movements, settlement, Procurement awards, legal compliance, accounting recognition, Ledger posting or access grants; no live communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

A catalogue listing, vendor assertion or stale cached quantity cannot prove inventory ownership, availability or safety. Record known physical facts and evidence status from their owner; order capability does not reserve stock. For receipt verification, bind current stock or source scope, exact quantity and owner evidence. Requested, observed, accepted and posted effects remain independent

# Integration

~~~text
qualified Inventory availability, supplier and Quality evidence
   ↓
Catalogue receipt verification contract
   ↓
advertised availability and provenance views
~~~

# Scalability

No semantic limit is imposed on eligible receipt verification work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect

# Errors

Return `AvailabilityUnverified`, `SourceIncomplete`, `StaleSnapshot`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved

# Serialization

Version `ProductId`, `OfferingEdition`, `InventorySnapshot`, `Scope`, `SourceRef`, `Basis`, `AvailabilityStatus`, `QualityStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ

# Testing

**Proposed; NotRun.** Rev176 named scenario (NotRun): Catalogue shows an active listing with cached quantity 10 but no fresh qualified Inventory snapshot. Display Unknown/marked stale, never guarantee 10 sellable. Exercise the archived receipt verification invariant under that exact scoped evidence; check unknown and wrong-scope proof independently and record no dependent effect
