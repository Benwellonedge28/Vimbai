<!-- Src Compatibility interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `api_compatibility.rs`, `legacy_book.rs`, `legacy_membership.rs`, `legacy_metadata.rs`, `legacy_sync.rs`, `legacy_tiers.rs`, `migration.rs`, `record_mapping.rs`, `verification.rs`. The pinned owner design declares `src/compatibility/mod.rs` at line 1732.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Check original identities and scoped joins as well as counts. Keep legacy profile labels and unknown values round-trippable. No upgrade replaces a verified history record without linked evidence. Expose only these mapped local interfaces: `api_compatibility.rs`, `legacy_book.rs`, `legacy_key_envelopes.rs`, `legacy_membership.rs`, `legacy_metadata.rs`, `legacy_sync.rs`, `legacy_tiers.rs`, `migration.rs`, `record_mapping.rs`, `verification.rs`. Importing the module changes no authority or durable state. Verify the declared composition of these previously qualified child contracts: `api_compatibility.rs`, `legacy_book.rs`, `legacy_membership.rs`, `legacy_metadata.rs`, `legacy_sync.rs`, `legacy_tiers.rs`, `migration.rs`, `record_mapping.rs`, `verification.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
pinned legacy records and module verification fixtures
   ↓
Src Compatibility interface composition
   ↓
cutover and compatibility review
~~~

# Scalability

No semantic limit is imposed on eligible compatibility module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CrosswalkMismatch`, `AmbiguousProfile`, `AcceptanceNotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `legacy_record_id`, `target_book_id`, `profile_mapping_revision`, `verification_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Equal Book counts but crossed owner IDs fail cutover; test all six launch profiles and unmapped legacy tiers without deleting historical records. For this module, compare closure over `api_compatibility.rs`, `legacy_book.rs`, `legacy_membership.rs`, `legacy_metadata.rs`, `legacy_sync.rs`, `legacy_tiers.rs`, `migration.rs`, `record_mapping.rs`, `verification.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

## As built, 2027-01-02

Built in `mod.rs`.
