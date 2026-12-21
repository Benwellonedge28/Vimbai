<!-- Src Verification interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `entitlement_verification.rs`, `graph_verification.rs`, `historical_verification.rs`, `ownership_verification.rs`, `reproducibility.rs`, `transfer_verification.rs`. The pinned owner design declares `src/verification/mod.rs` at line 843.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Compose these declared local contracts without new administrative or financial effects: `entitlement_verification`, `graph_verification`, `historical_verification`, `ownership_verification`, `reproducibility`, `transfer_verification`. Admission and mutation remain with their individual contracts. Every accepted decision must match tenant, applicable Book, exact object and owner scope. Economic, legal, beneficial, governance and custodial measures must not be substituted for one another. Verify the declared composition of these previously qualified child contracts: `entitlement_verification.rs`, `graph_verification.rs`, `historical_verification.rs`, `ownership_verification.rs`, `reproducibility.rs`, `transfer_verification.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Pinned fixtures and owner facts
   ↓
Src Verification interface composition
   ↓
Ownership acceptance review
~~~

# Scalability

No semantic limit is imposed on eligible verification records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by pinned source edition, stable mapping key and deterministic fixture sequence. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Stage upgrades in isolation and keep original source intact. Use safe Rust, bounded fixtures and reproducible running budgets.

# Errors

Use typed MappingAmbiguous / ReceiptMismatch / ActivationBlocked / NotRun outcomes. Preserve qualified prior state when a request is denied or unconfirmed; unknown is not lack of an obligation, legacy value or zero.

# Serialization

Version boundary fields `fixture_ref`, `pin`, `scope`, `expected`, `observed`. Store stable IDs, exact quantities or reduced rational fractions with explicit basis; currency and unit never inferred from display. Preserve absent, null and unsupported distinctly.

# Testing

**Proposed; NotRun.** Migration mismatch and measured scalability (NotRun). Import same counts and quantities with one legacy class mapped to wrong stable issuer; block activation. Preserve legacy responses and immutable historical source. For projected scale, record seed, dataset and configuration, compare correctness against small reference and vary breadth/depth plus restriction mix before interpreting benchmarks. For this module, compare closure over `entitlement_verification.rs`, `graph_verification.rs`, `historical_verification.rs`, `ownership_verification.rs`, `reproducibility.rs`, `transfer_verification.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
