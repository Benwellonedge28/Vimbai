<!-- Src Foundation composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src foundation module surface and declared child composition, including `canonical_reference.rs`, `effective_period.rs`, `identifiers.rs`, `invariants.rs`, `operation_context.rs`, `operation_identity.rs`, `provenance.rs`, `recorded_time.rs`, `revision.rs`, `scope.rs`. The pinned owner design declares `src/foundation/mod.rs` at line 332.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Catalogue owns descriptive offerings, not stock or contract state. Identity is stable across revised display labels; a code/alias is contextual. Planned, draft, active and retired are separate; deactivation does not rewrite existing quotes or inventory records. Expose these mapped children: `canonical_reference.rs`, `effective_period.rs`, `identifiers.rs`, `invariants.rs`, `operation_context.rs`, `operation_identity.rs`, `provenance.rs`, `recorded_time.rs`, `revision.rs`, `scope.rs`. Module load is inert and cannot alter stock, offer or approval. Keep the previously verified interfaces `canonical_reference.rs`, `effective_period.rs`, `identifiers.rs`, `invariants.rs`, `operation_context.rs`, `operation_identity.rs`, `provenance.rs`, `recorded_time.rs`, `revision.rs`, `scope.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
authorized scope and qualified product/service identities
   ↓
Src Foundation composition boundary
   ↓
versioned catalogue and consumers
~~~

# Scalability

No semantic limit is imposed on eligible foundation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `IdentityConflict`, `ScopeMismatch`, `UnknownEdition`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `CatalogueId`, `OfferingId`, `Scope`, `Kind`, `OwnerRef`, `ExternalAlias`, `Edition`, `EffectivePeriod`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Renaming an offering retains the original ID and quote links. The same alias used by another authorized Catalogue cannot bind that entry by label. Exercise the composition with the verified neighboring interfaces `canonical_reference.rs`, `effective_period.rs`, `identifiers.rs`, `invariants.rs`, `operation_context.rs`, `operation_identity.rs`, `provenance.rs`, `recorded_time.rs`, `revision.rs`, `scope.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
