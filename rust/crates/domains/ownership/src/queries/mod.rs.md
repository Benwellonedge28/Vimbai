<!-- Src Queries module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named queries module interfaces, including `beneficial_owner_query.rs`, `control_query.rs`, `entitlement_query.rs`, `filters.rs`, `historical_query.rs`, `holdings_query.rs`, `object_query.rs`, `owner_query.rs`, `ownership_graph_query.rs`, `pagination.rs`, `restriction_query.rs`. The pinned owner design declares `src/queries/mod.rs` at line 741.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Compose these declared local contracts without new administrative or financial effects: `beneficial_owner_query`, `control_query`, `entitlement_query`, `filters`, `historical_query`, `holdings_query`, `object_query`, `owner_query`, `ownership_graph_query`, `pagination`, `restriction_query`. Admission and mutation remain with their individual contracts. Every accepted decision must match tenant, applicable Book, exact object and owner scope. Economic, legal, beneficial, governance and custodial measures must not be substituted for one another. Expose each previously verified child interface only in its declared role: `beneficial_owner_query.rs`, `control_query.rs`, `entitlement_query.rs`, `filters.rs`, `historical_query.rs`, `holdings_query.rs`, `object_query.rs`, `owner_query.rs`, `ownership_graph_query.rs`, `pagination.rs`, `restriction_query.rs`. Importing the group dispatches no work.

# Integration

~~~text
Authorized scoped read request
   ↓
Src Queries module boundary
   ↓
Historical and current ownership views
~~~

# Scalability

No semantic limit is imposed on eligible queries records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by approved input version, scope, recorded cutoff and qualified owner result ID. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Use bounded port requests and page sizes, and qualify owner evidence without persisting credentials or unnecessary private records.

# Errors

Use typed EvidenceMissing / WrongOwner / UnsupportedBasis / ScopeMismatch outcomes. Preserve qualified prior state when a request is denied or unconfirmed; unknown is not lack of an obligation, legacy value or zero.

# Serialization

Version boundary fields `query_scope`, `as_of`, `revision`, `cursor`, `coverage`. Store stable IDs, exact quantities or reduced rational fractions with explicit basis; currency and unit never inferred from display. Preserve absent, null and unsupported distinctly.

# Testing

**Proposed; NotRun.** Register and financial independence (NotRun). Ten registered shares at USD2 subscription price imply USD20 subscribed basis, not paid. Confirm USD12 received and applied to stated scope. Keep USD8 unpaid and qualify Ledger effect only when matching owned durable receipt is present. An equal USD12 receipt for another issuer or Book does not qualify, and ownership does not initiate payout. In a synthetic composition fixture, import each previously qualified child (`beneficial_owner_query.rs`, `control_query.rs`, `entitlement_query.rs`, `filters.rs`, `historical_query.rs`, `holdings_query.rs`, `object_query.rs`, `owner_query.rs`, `ownership_graph_query.rs`, `pagination.rs`, `restriction_query.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
