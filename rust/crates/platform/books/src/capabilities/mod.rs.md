<!-- Src Capabilities interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `activation.rs`, `availability.rs`, `compatibility.rs`, `constraints.rs`, `deactivation.rs`, `definition.rs`, `dependencies.rs`, `entitlements.rs`, `registry.rs`, `resolution.rs`, `validation.rs`. The pinned owner design declares `src/capabilities/mod.rs` at line 516.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Personal, Household, Community, Hustle, Sole Trader and Company use one Book engine and stable type IDs. Preserve Group, Business and Nonprofit records and distinguish legacy wire tier from new profile; missing or unknown types are unresolved, never Personal by default. Expose only these mapped local interfaces: `activation.rs`, `availability.rs`, `compatibility.rs`, `constraints.rs`, `deactivation.rs`, `definition.rs`, `dependencies.rs`, `entitlements.rs`, `registry.rs`, `resolution.rs`, `validation.rs`. Importing the module changes no authority or durable state. Verify the declared composition of these previously qualified child contracts: `activation.rs`, `availability.rs`, `compatibility.rs`, `constraints.rs`, `deactivation.rs`, `definition.rs`, `dependencies.rs`, `entitlements.rs`, `registry.rs`, `resolution.rs`, `validation.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
authorized Book creation context and profile catalogue
   ↓
Src Capabilities interface composition
   ↓
Book registry and consuming applications
~~~

# Scalability

No semantic limit is imposed on eligible capabilities module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ProfileUnknown`, `LegacyMappingAmbiguous`, `CapabilityUnavailable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `book_id`, `book_type_id`, `profile_edition`, `legacy_tier`, `owner_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Create fixtures for all six launch profiles. Keep Hustle separate from Sole Trader; legacy Business with ambiguous intent stays unresolved, and legacy Nonprofit is preserved instead of relabelled. For this module, compare closure over `activation.rs`, `availability.rs`, `compatibility.rs`, `constraints.rs`, `deactivation.rs`, `definition.rs`, `dependencies.rs`, `entitlements.rs`, `registry.rs`, `resolution.rs`, `validation.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

## As built, 2027-01-02

Built in `mod.rs`.
