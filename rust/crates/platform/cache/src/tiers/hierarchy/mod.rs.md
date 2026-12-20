<!-- Src Tiers Hierarchy interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `hierarchy_verification.rs`, `tier_demotion.rs`, `tier_invalidation.rs`, `tier_lookup.rs`, `tier_promotion.rs`, `tier_selection.rs`. The pinned owner design declares `src/tiers/hierarchy/mod.rs` at line 698.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

A cache is a derived copy, never authoritative evidence. Cache miss, expired, unavailable, negative result and valid null remain distinct; backend substitution cannot change this contract. Expose the mapped local interfaces: `hierarchy_verification.rs`, `tier_demotion.rs`, `tier_invalidation.rs`, `tier_lookup.rs`, `tier_promotion.rs`, `tier_selection.rs`. Importing the module performs no cache population, authoritative write or reference activation. Verify the declared composition of these previously qualified child contracts: `hierarchy_verification.rs`, `tier_demotion.rs`, `tier_invalidation.rs`, `tier_lookup.rs`, `tier_promotion.rs`, `tier_selection.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
owning source response and approved cache policy
   ↓
Src Tiers Hierarchy interface composition
   ↓
scoped acceleration consumer
~~~

# Scalability

No semantic limit is imposed on eligible tiers / hierarchy module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `BackendUnavailable`, `PolicyUnknown`, `EntryUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `namespace_id`, `policy_edition`, `source_revision`, `value_kind`, `backend_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Disable shared cache during a report lookup. A supported authoritative path still produces the same result; cache unavailability is not a zero balance. For this module, compare closure over `hierarchy_verification.rs`, `tier_demotion.rs`, `tier_invalidation.rs`, `tier_lookup.rs`, `tier_promotion.rs`, `tier_selection.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
