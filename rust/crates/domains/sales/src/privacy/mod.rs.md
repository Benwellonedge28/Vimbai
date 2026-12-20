<!-- Src Privacy interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `channel_visibility.rs`, `commercial_confidentiality.rs`, `consent_reference.rs`, `customer_privacy.rs`, `data_classification.rs`, `diagnostics_redaction.rs`, `disclosure_policy_reference.rs`, `organisation_isolation.rs`, `pricing_confidentiality.rs`, `retention_reference.rs`, `sovereignty_constraints.rs`. The pinned owner design declares `src/privacy/mod.rs` at line 2610.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Export stable approved interfaces for `channel_visibility.rs`, `commercial_confidentiality.rs`, `consent_reference.rs`, `customer_privacy.rs`, `data_classification.rs`, `diagnostics_redaction.rs`, `disclosure_policy_reference.rs`, `organisation_isolation.rs`, `pricing_confidentiality.rs`, `retention_reference.rs`, `sovereignty_constraints.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Verify the declared composition of these previously qualified child contracts: `channel_visibility.rs`, `commercial_confidentiality.rs`, `consent_reference.rs`, `customer_privacy.rs`, `data_classification.rs`, `diagnostics_redaction.rs`, `disclosure_policy_reference.rs`, `organisation_isolation.rs`, `pricing_confidentiality.rs`, `retention_reference.rs`, `sovereignty_constraints.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved consent, retention and security classification policy
   ↓
Src Privacy interface composition
   ↓
minimum authorized Sales disclosures
~~~

# Scalability

No semantic limit is imposed on valid Sales records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by policy/consent edition and access decision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for purpose, recipient, scope/field mask, source and expiry. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Approval and privacy regression. Approve named order V1 then edit it to V2; stale consent cannot qualify. Revoke same actor before export continuation; no unauthorized record IDs, counts, fields or history through query, diagnostics or cache. For this module, compare closure over `channel_visibility.rs`, `commercial_confidentiality.rs`, `consent_reference.rs`, `customer_privacy.rs`, `data_classification.rs`, `diagnostics_redaction.rs`, `disclosure_policy_reference.rs`, `organisation_isolation.rs`, `pricing_confidentiality.rs`, `retention_reference.rs`, `sovereignty_constraints.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
