<!-- Src Reconciliation module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named reconciliation module interfaces, including `custody_reconciliation.rs`, `discrepancy_resolution.rs`, `entitlement_reconciliation.rs`, `equity_reconciliation.rs`, `external_registry_reconciliation.rs`, `holdings_conservation.rs`, `issuance_reconciliation.rs`, `ledger_reference_reconciliation.rs`, `register_reconciliation.rs`. The pinned owner design declares `src/reconciliation/mod.rs` at line 766.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Compose these declared local contracts without new administrative or financial effects: `custody_reconciliation`, `discrepancy_resolution`, `entitlement_reconciliation`, `equity_reconciliation`, `external_registry_reconciliation`, `holdings_conservation`, `issuance_reconciliation`, `ledger_reference_reconciliation`, `register_reconciliation`. Admission and mutation remain with their individual contracts. Every accepted decision must match tenant, applicable Book, exact object and owner scope. Economic, legal, beneficial, governance and custodial measures must not be substituted for one another. Expose each previously verified child interface only in its declared role: `custody_reconciliation.rs`, `discrepancy_resolution.rs`, `entitlement_reconciliation.rs`, `equity_reconciliation.rs`, `external_registry_reconciliation.rs`, `holdings_conservation.rs`, `issuance_reconciliation.rs`, `ledger_reference_reconciliation.rs`, `register_reconciliation.rs`. Importing the group dispatches no work.

# Integration

~~~text
Independent register, custodian and financial sources
   ↓
Src Reconciliation module boundary
   ↓
Ownership discrepancy review
~~~

# Scalability

No semantic limit is imposed on eligible reconciliation records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by approved input version, scope, recorded cutoff and qualified owner result ID. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Use bounded port requests and page sizes, and qualify owner evidence without persisting credentials or unnecessary private records.

# Errors

Use typed EvidenceMissing / WrongOwner / UnsupportedBasis / ScopeMismatch outcomes. Preserve qualified prior state when a request is denied or unconfirmed; unknown is not lack of an obligation, legacy value or zero.

# Serialization

Version boundary fields `case_id`, `evidence_refs`, `amount_or_units`, `scope`, `disposition`. Store stable IDs, exact quantities or reduced rational fractions with explicit basis; currency and unit never inferred from display. Preserve absent, null and unsupported distinctly.

# Testing

**Proposed; NotRun.** Register and financial independence (NotRun). Ten registered shares at USD2 subscription price imply USD20 subscribed basis, not paid. Confirm USD12 received and applied to stated scope. Keep USD8 unpaid and qualify Ledger effect only when matching owned durable receipt is present. An equal USD12 receipt for another issuer or Book does not qualify, and ownership does not initiate payout. In a synthetic composition fixture, import each previously qualified child (`custody_reconciliation.rs`, `discrepancy_resolution.rs`, `entitlement_reconciliation.rs`, `equity_reconciliation.rs`, `external_registry_reconciliation.rs`, `holdings_conservation.rs`, `issuance_reconciliation.rs`, `ledger_reference_reconciliation.rs`, `register_reconciliation.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
