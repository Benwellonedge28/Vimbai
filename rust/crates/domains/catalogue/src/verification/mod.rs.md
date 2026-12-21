<!-- Src Verification interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `definition_verification.rs`, `export_verification.rs`, `price_verification.rs`, `provenance_verification.rs`, `receipt_verification.rs`, `revision_verification.rs`, `snapshot_verification.rs`, `verification_result.rs`. The pinned owner design declares `src/verification/mod.rs` at line 2802.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

A catalogue listing, vendor assertion or stale cached quantity cannot prove inventory ownership, availability or safety. Record known physical facts and evidence status from their owner; order capability does not reserve stock. Expose these mapped children: `definition_verification.rs`, `export_verification.rs`, `price_verification.rs`, `provenance_verification.rs`, `receipt_verification.rs`, `revision_verification.rs`, `snapshot_verification.rs`, `verification_result.rs`. Module load is inert and cannot alter stock, offer or approval. Verify the declared composition of these previously qualified child contracts: `definition_verification.rs`, `export_verification.rs`, `price_verification.rs`, `provenance_verification.rs`, `receipt_verification.rs`, `revision_verification.rs`, `snapshot_verification.rs`, `verification_result.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified Inventory availability, supplier and Quality evidence
   ↓
Src Verification interface composition
   ↓
advertised availability and provenance views
~~~

# Scalability

No semantic limit is imposed on eligible verification module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AvailabilityUnverified`, `SourceIncomplete`, `StaleSnapshot`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ProductId`, `OfferingEdition`, `InventorySnapshot`, `Scope`, `SourceRef`, `Basis`, `AvailabilityStatus`, `QualityStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Catalogue shows an active listing with cached quantity 10 but no fresh qualified Inventory snapshot. Display Unknown/marked stale, never guarantee 10 sellable. For this module, compare closure over `definition_verification.rs`, `export_verification.rs`, `price_verification.rs`, `provenance_verification.rs`, `receipt_verification.rs`, `revision_verification.rs`, `snapshot_verification.rs`, `verification_result.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
