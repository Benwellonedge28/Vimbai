<!-- Catalogue chain of custody reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the chain of custody reference contract for Catalogue `traceability`. The planned target `src/traceability/chain_of_custody_reference.rs` appears in the pinned master at source line 1237.

# Does not own

This file does not own Inventory stock/movements, settlement, Procurement awards, legal compliance, accounting recognition, Ledger posting or access grants; no live external communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

A catalogue listing, vendor assertion or stale cached quantity cannot prove inventory ownership, availability or safety. Record known physical facts and evidence status from their owner; order capability does not reserve stock. For chain of custody reference, bind current stock or source scope, exact quantity and owner evidence. Requested, observed, accepted and posted effects remain independent

# Integration

~~~text
qualified Inventory availability, supplier and Quality evidence
   ↓
Catalogue chain of custody reference contract
   ↓
advertised availability and provenance views
~~~

# Scalability

No semantic limit is imposed on eligible chain of custody reference work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect

# Errors

Return `AvailabilityUnverified`, `SourceIncomplete`, `StaleSnapshot`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved

# Serialization

Version `ProductId`, `OfferingEdition`, `InventorySnapshot`, `Scope`, `SourceRef`, `Basis`, `AvailabilityStatus`, `QualityStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ

# Testing

**Proposed; NotRun.** Rev176 named scenario (NotRun): Catalogue shows an active listing with cached quantity 10 but no fresh qualified Inventory snapshot. Display Unknown/marked stale, never guarantee 10 sellable. Check the archived chain of custody reference invariant at this exact owner boundary. Assert that missing or incompatible proof does not qualify a new dependent effect
