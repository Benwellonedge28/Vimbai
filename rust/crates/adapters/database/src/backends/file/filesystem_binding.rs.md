<!-- Filesystem binding; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/backends/file/filesystem_binding.rs` responsibility in the Database design. Verify actual backend supports required generation publication and durability operations before promising them; disallow unstated filesystem fallbacks. The planned target `src/backends/file/filesystem_binding.rs` is declared in its pinned owner design, line 846.

# Does not own

This file does not own application access policy, cryptographic primitives, authority issuance, source-domain accounting meaning or the business decision to post or move money.

# Invariants

Verify actual backend supports required generation publication and durability operations before promising them; disallow unstated filesystem fallbacks. Qualify the applicable `FileGeneration, ExpectedHead, EffectId, ManifestRef` at current scope, role and provider epoch. Return typed observed state and evidence; no alternate provider or weaker behavior is selected after a refusal.

# Integration

~~~text
Authorized legacy file operations
   ↓
Filesystem binding
   ↓
File compatibility or migration receipt
~~~

# Scalability

No semantic limit is imposed on the number of records, Books or historical operations. Constrain execution using configured per-work budgets and stable, cut-bound continuation. An incomplete stream or partial set is not a qualified result.

# Determinism

Use fixed operation identity, authorized scope, expected revision and pinned cut for logical results. Provider scheduling and physical row order never decide posting eligibility, stable projection ordering or migration equivalence.

# Resource safety

Use safe Rust and established provider libraries. Track reservation and cancellation separately from operation outcome; do not leak pooled sessions, raw secrets or unrestricted queries. Stage before irreversible publication and verify isolated evidence.

# Errors

Distinguish `GenerationConflict, VerificationIncomplete or OutcomeUnknown` and invalid input. Known precommit rejection is not identical to unknown post-submit outcome; retain original key and reconcile through verified provider lookup.

# Serialization

Version the relevant `FileGeneration, ExpectedHead, EffectId, ManifestRef`; encode exact IDs, units and Money without rounding, and preserve absent, explicit null and zero. Public provider results expose safe evidence references instead of credentials, connection strings or raw records.

# Testing

**Proposed; NotRun.** Fixture expected outcome: Interrupt after staging and before rename; older generation stays active. Interrupt after replacement before durable directory evidence; do not certify power-loss durability merely because readback opens the file. Module assertion: A successful reopen after replacement is insufficient to claim directory persistence when the explicit durability observation is missing.
