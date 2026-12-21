<!-- Src Model interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `capital_structure.rs`, `equity_entity.rs`, `equity_event.rs`, `equity_interest.rs`, `equity_movement.rs`, `instrument.rs`, `ownership_position.rs`, `restrictions.rs`, `rights.rs`, `status.rs`. The pinned owner design declares `src/model/mod.rs` at line 289.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Equity terms, registered holdings, voting rights and Book permissions are distinct. Do not promote proposals, economic relationships or assumption data to active ownership. Expose the mapped local interfaces: `capital_structure.rs`, `equity_entity.rs`, `equity_event.rs`, `equity_interest.rs`, `equity_movement.rs`, `instrument.rs`, `ownership_position.rs`, `restrictions.rs`, `rights.rs`, `status.rs`. Importing the module commits nothing and changes no authority. Verify the declared composition of these previously qualified child contracts: `capital_structure.rs`, `equity_entity.rs`, `equity_event.rs`, `equity_interest.rs`, `equity_movement.rs`, `instrument.rs`, `ownership_position.rs`, `restrictions.rs`, `rights.rs`, `status.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved instrument terms and verified ownership relationships
   ↓
Src Model interface composition
   ↓
scoped Equity register
~~~

# Scalability

No semantic limit is imposed on eligible model module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `HolderUnverified`, `EditionConflict`, `AuthorityDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `entity_id`, `instrument_edition`, `holder_ref`, `rights_revision`, `effective_date`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A share certificate draft and a proposed holder change do not increase verified shares or give access to the Book. For this module, compare closure over `capital_structure.rs`, `equity_entity.rs`, `equity_event.rs`, `equity_interest.rs`, `equity_movement.rs`, `instrument.rs`, `ownership_position.rs`, `restrictions.rs`, `rights.rs`, `status.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
