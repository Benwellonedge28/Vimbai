<!-- Src Instruments interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `contract_reference.rs`, `instrument_reference.rs`, `listing_reference.rs`, `symbol_history.rs`, `symbol_mapping.rs`, `underlying_reference.rs`. The pinned owner design declares `src/instruments/mod.rs` at line 443.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Price symbols are aliases tied to venue, unit and valid time; read or redistribution requires approved rights. Source registration alone says nothing about quote validity. Expose only the mapped local interfaces: `contract_reference.rs`, `instrument_reference.rs`, `instrument_resolution.rs`, `listing_reference.rs`, `provider_symbol.rs`, `symbol_history.rs`, `symbol_mapping.rs`, `underlying_reference.rs`. Importing the module makes no provider call and records no financial effect. Verify the declared composition of these previously qualified child contracts: `contract_reference.rs`, `instrument_reference.rs`, `listing_reference.rs`, `symbol_history.rs`, `symbol_mapping.rs`, `underlying_reference.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
authorized source inventory and canonical instrument references
   ↓
Src Instruments interface composition
   ↓
observation intake and scoped consumers
~~~

# Scalability

No semantic limit is imposed on eligible instruments module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AmbiguousInstrument`, `SourceUnqualified`, `UseNotPermitted`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `instrument_id`, `venue_id`, `source_id`, `mapping_revision`, `rights_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Ticker ABC maps to two issuers across venues; omit venue and the system returns ambiguity rather than supplying a price. For this module, compare closure over `contract_reference.rs`, `instrument_reference.rs`, `listing_reference.rs`, `symbol_history.rs`, `symbol_mapping.rs`, `underlying_reference.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
