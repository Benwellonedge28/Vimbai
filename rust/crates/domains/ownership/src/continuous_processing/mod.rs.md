<!-- Src Continuous Processing interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `control_refresh.rs`, `entitlement_refresh.rs`, `incremental_holdings.rs`, `incremental_ownership_graph.rs`, `processing_watermark.rs`, `projection_recovery.rs`. The pinned owner design declares `src/continuous_processing/mod.rs` at line 732.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Compose these declared local contracts without new administrative or financial effects: `control_refresh`, `entitlement_refresh`, `incremental_holdings`, `incremental_ownership_graph`, `processing_watermark`, `projection_recovery`. Admission and mutation remain with their individual contracts. Every accepted decision must match tenant, applicable Book, exact object and owner scope. Economic, legal, beneficial, governance and custodial measures must not be substituted for one another. Verify the declared composition of these previously qualified child contracts: `control_refresh.rs`, `entitlement_refresh.rs`, `incremental_holdings.rs`, `incremental_ownership_graph.rs`, `processing_watermark.rs`, `projection_recovery.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Committed ownership operations and independent receipts
   ↓
Src Continuous Processing interface composition
   ↓
Ownership projection jobs
~~~

# Scalability

No semantic limit is imposed on eligible continuous processing records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by causal prerequisites then original owner sequence and operation ID. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Bound queues and preserve durable checkpoints. Never hold a write lock through owner I/O or fall back to a new ID.

# Errors

Use typed OwnerUnavailable / AuthorityExpired / ChangedIntent / OutcomeUnknown outcomes. Preserve qualified prior state when a request is denied or unconfirmed; unknown is not lack of an obligation, legacy value or zero.

# Serialization

Version boundary fields `job_id`, `checkpoint`, `source_revision`, `snapshot`, `outcome`. Store stable IDs, exact quantities or reduced rational fractions with explicit basis; currency and unit never inferred from display. Preserve absent, null and unsupported distinctly.

# Testing

**Proposed; NotRun.** Temporal and offline replay (NotRun). On device D, record a proposed transfer of eight units on scoped edition 9. Authority is revoked before reconnect; retain draft but do not move title. Separately, inject a lost reply after an authorized transfer commits; same original ID and intent resolves once, altered units conflict. A backdated correction produces a distinct restated view without changing the prior recorded cutoff. For this module, compare closure over `control_refresh.rs`, `entitlement_refresh.rs`, `incremental_holdings.rs`, `incremental_ownership_graph.rs`, `processing_watermark.rs`, `projection_recovery.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
