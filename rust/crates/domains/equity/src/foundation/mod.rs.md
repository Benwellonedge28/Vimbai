<!-- Src Foundation composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src foundation module surface and declared child composition, including `context.rs`, `effective_date.rs`, `identifiers.rs`, `invariants.rs`, `ownership_fraction.rs`, `quantity.rs`, `validation.rs`, `version.rs`. The pinned owner design declares `src/foundation/mod.rs` at line 278.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Equity terms, registered holdings, voting rights and Book permissions are distinct. Do not promote proposals, economic relationships or assumption data to active ownership. Expose the mapped local interfaces: `context.rs`, `effective_date.rs`, `identifiers.rs`, `invariants.rs`, `ownership_fraction.rs`, `quantity.rs`, `validation.rs`, `version.rs`. Importing the module commits nothing and changes no authority. Keep the previously verified interfaces `context.rs`, `effective_date.rs`, `identifiers.rs`, `invariants.rs`, `ownership_fraction.rs`, `quantity.rs`, `validation.rs`, `version.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
approved instrument terms and verified ownership relationships
   ↓
Src Foundation composition boundary
   ↓
scoped Equity register
~~~

# Scalability

No semantic limit is imposed on eligible foundation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `HolderUnverified`, `EditionConflict`, `AuthorityDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `entity_id`, `instrument_edition`, `holder_ref`, `rights_revision`, `effective_date`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A share certificate draft and a proposed holder change do not increase verified shares or give access to the Book. Exercise the composition with the verified neighboring interfaces `context.rs`, `effective_date.rs`, `identifiers.rs`, `invariants.rs`, `ownership_fraction.rs`, `quantity.rs`, `validation.rs`, `version.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
