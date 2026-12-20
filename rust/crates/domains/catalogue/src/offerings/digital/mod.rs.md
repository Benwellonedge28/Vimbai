<!-- Src Offerings Digital interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `access_duration.rs`, `content_reference.rs`, `delivery_reference.rs`, `device_allowance.rs`, `digital_definition.rs`. The pinned owner design declares `src/offerings/digital/mod.rs` at line 555.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Catalogue owns descriptive offerings, not stock or contract state. Identity is stable across revised display labels; a code/alias is contextual. Planned, draft, active and retired are separate; deactivation does not rewrite existing quotes or inventory records. Expose these mapped children: `access_duration.rs`, `content_reference.rs`, `delivery_reference.rs`, `device_allowance.rs`, `digital_definition.rs`, `licence_conditions.rs`, `licence_metric.rs`. Module load is inert and cannot alter stock, offer or approval. Verify the declared composition of these previously qualified child contracts: `access_duration.rs`, `content_reference.rs`, `delivery_reference.rs`, `device_allowance.rs`, `digital_definition.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
authorized scope and qualified product/service identities
   ↓
Src Offerings Digital interface composition
   ↓
versioned catalogue and consumers
~~~

# Scalability

No semantic limit is imposed on eligible offerings / digital module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `IdentityConflict`, `ScopeMismatch`, `UnknownEdition`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `CatalogueId`, `OfferingId`, `Scope`, `Kind`, `OwnerRef`, `ExternalAlias`, `Edition`, `EffectivePeriod`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Renaming an offering retains the original ID and quote links. The same alias used by another authorized Catalogue cannot bind that entry by label. For this module, compare closure over `access_duration.rs`, `content_reference.rs`, `delivery_reference.rs`, `device_allowance.rs`, `digital_definition.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
