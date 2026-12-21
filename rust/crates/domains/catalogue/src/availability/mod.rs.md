<!-- Src Availability interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `availability_condition.rs`, `availability_context.rs`, `availability_definition.rs`, `availability_period.rs`, `availability_snapshot.rs`, `channel_availability.rs`, `freshness.rs`, `location_availability.rs`, `operational_availability_reference.rs`, `reservation_reference.rs`, `resolution.rs`, `seasonal_availability.rs`. The pinned owner design declares `src/availability/mod.rs` at line 1121.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

A catalogue listing, vendor assertion or stale cached quantity cannot prove inventory ownership, availability or safety. Record known physical facts and evidence status from their owner; order capability does not reserve stock. Expose these mapped children: `availability_condition.rs`, `availability_context.rs`, `availability_definition.rs`, `availability_period.rs`, `availability_snapshot.rs`, `channel_availability.rs`, `freshness.rs`, `location_availability.rs`, `operational_availability_reference.rs`, `reservation_reference.rs`, `resolution.rs`, `seasonal_availability.rs`. Module load is inert and cannot alter stock, offer or approval. Verify the declared composition of these previously qualified child contracts: `availability_condition.rs`, `availability_context.rs`, `availability_definition.rs`, `availability_period.rs`, `availability_snapshot.rs`, `channel_availability.rs`, `freshness.rs`, `location_availability.rs`, `operational_availability_reference.rs`, `reservation_reference.rs`, `resolution.rs`, `seasonal_availability.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified Inventory availability, supplier and Quality evidence
   ↓
Src Availability interface composition
   ↓
advertised availability and provenance views
~~~

# Scalability

No semantic limit is imposed on eligible availability module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AvailabilityUnverified`, `SourceIncomplete`, `StaleSnapshot`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ProductId`, `OfferingEdition`, `InventorySnapshot`, `Scope`, `SourceRef`, `Basis`, `AvailabilityStatus`, `QualityStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Catalogue shows an active listing with cached quantity 10 but no fresh qualified Inventory snapshot. Display Unknown/marked stale, never guarantee 10 sellable. For this module, compare closure over `availability_condition.rs`, `availability_context.rs`, `availability_definition.rs`, `availability_period.rs`, `availability_snapshot.rs`, `channel_availability.rs`, `freshness.rs`, `location_availability.rs`, `operational_availability_reference.rs`, `reservation_reference.rs`, `resolution.rs`, `seasonal_availability.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
