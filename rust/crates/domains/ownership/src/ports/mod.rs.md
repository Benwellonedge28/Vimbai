<!-- Src Ports interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `actuarial_provider.rs`, `asset_reference_provider.rs`, `contract_provider.rs`, `evidence_provider.rs`, `identity_reference_provider.rs`, `instrument_provider.rs`, `organisation_reference_provider.rs`, `ownership_repository.rs`, `policy_provider.rs`, `posting_confirmation.rs`, `transaction_context.rs`, `valuation_provider.rs`. The pinned owner design declares `src/ports/mod.rs` at line 790.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Compose these declared local contracts without new administrative or financial effects: `actuarial_provider`, `asset_reference_provider`, `contract_provider`, `evidence_provider`, `identity_reference_provider`, `instrument_provider`, `organisation_reference_provider`, `ownership_repository`, `policy_provider`, `posting_confirmation`, `transaction_context`, `valuation_provider`. Admission and mutation remain with their individual contracts. Every accepted decision must match tenant, applicable Book, exact object and owner scope. Economic, legal, beneficial, governance and custodial measures must not be substituted for one another. Verify the declared composition of these previously qualified child contracts: `actuarial_provider.rs`, `asset_reference_provider.rs`, `contract_provider.rs`, `evidence_provider.rs`, `identity_reference_provider.rs`, `instrument_provider.rs`, `organisation_reference_provider.rs`, `ownership_repository.rs`, `policy_provider.rs`, `posting_confirmation.rs`, `transaction_context.rs`, `valuation_provider.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Ownership commands and authorized callers
   ↓
Src Ports interface composition
   ↓
Independent semantic owners
~~~

# Scalability

No semantic limit is imposed on eligible ports records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by approved input version, scope, recorded cutoff and qualified owner result ID. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Use bounded port requests and page sizes, and qualify owner evidence without persisting credentials or unnecessary private records.

# Errors

Use typed EvidenceMissing / WrongOwner / UnsupportedBasis / ScopeMismatch outcomes. Preserve qualified prior state when a request is denied or unconfirmed; unknown is not lack of an obligation, legacy value or zero.

# Serialization

Version boundary fields `port`, `scope`, `operation_id`, `revision`, `evidence_kind`. Store stable IDs, exact quantities or reduced rational fractions with explicit basis; currency and unit never inferred from display. Preserve absent, null and unsupported distinctly.

# Testing

**Proposed; NotRun.** Register and financial independence (NotRun). Ten registered shares at USD2 subscription price imply USD20 subscribed basis, not paid. Confirm USD12 received and applied to stated scope. Keep USD8 unpaid and qualify Ledger effect only when matching owned durable receipt is present. An equal USD12 receipt for another issuer or Book does not qualify, and ownership does not initiate payout. For this module, compare closure over `actuarial_provider.rs`, `asset_reference_provider.rs`, `contract_provider.rs`, `evidence_provider.rs`, `identity_reference_provider.rs`, `instrument_provider.rs`, `organisation_reference_provider.rs`, `ownership_repository.rs`, `policy_provider.rs`, `posting_confirmation.rs`, `transaction_context.rs`, `valuation_provider.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
