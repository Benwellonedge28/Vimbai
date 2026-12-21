<!-- Src Valuation Inputs composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src valuation inputs module surface and declared child composition, including `actuarial_result_reference.rs`, `economic_rights_inputs.rs`, `interest_valuation_reference.rs`, `life_interest_inputs.rs`, `restriction_inputs.rs`, `underlying_asset_reference.rs`, `valuation_evidence.rs`. The pinned owner design declares `src/valuation_inputs/mod.rs` at line 651.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Compose these declared local contracts without new administrative or financial effects: `actuarial_result_reference`, `economic_rights_inputs`, `interest_valuation_reference`, `life_interest_inputs`, `restriction_inputs`, `underlying_asset_reference`, `valuation_evidence`. Admission and mutation remain with their individual contracts. Every accepted decision must match tenant, applicable Book, exact object and owner scope. Economic, legal, beneficial, governance and custodial measures must not be substituted for one another. Keep the previously verified interfaces `actuarial_result_reference.rs`, `economic_rights_inputs.rs`, `interest_valuation_reference.rs`, `life_interest_inputs.rs`, `restriction_inputs.rs`, `underlying_asset_reference.rs`, `valuation_evidence.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
Actuarial, Valuation and approved rights owners
   ↓
Src Valuation Inputs composition boundary
   ↓
Ownership qualified valuation requests
~~~

# Scalability

No semantic limit is imposed on eligible valuation inputs records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by approved input version, scope, recorded cutoff and qualified owner result ID. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Use bounded port requests and page sizes, and qualify owner evidence without persisting credentials or unnecessary private records.

# Errors

Use typed EvidenceMissing / WrongOwner / UnsupportedBasis / ScopeMismatch outcomes. Preserve qualified prior state when a request is denied or unconfirmed; unknown is not lack of an obligation, legacy value or zero.

# Serialization

Version boundary fields `interest_ref`, `basis`, `as_of`, `amount_currency`, `input_refs`. Store stable IDs, exact quantities or reduced rational fractions with explicit basis; currency and unit never inferred from display. Preserve absent, null and unsupported distinctly.

# Testing

**Proposed; NotRun.** Register and financial independence (NotRun). Ten registered shares at USD2 subscription price imply USD20 subscribed basis, not paid. Confirm USD12 received and applied to stated scope. Keep USD8 unpaid and qualify Ledger effect only when matching owned durable receipt is present. An equal USD12 receipt for another issuer or Book does not qualify, and ownership does not initiate payout. Exercise the composition with the verified neighboring interfaces `actuarial_result_reference.rs`, `economic_rights_inputs.rs`, `interest_valuation_reference.rs`, `life_interest_inputs.rs`, `restriction_inputs.rs`, `underlying_asset_reference.rs`, `valuation_evidence.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
