<!-- Src Markets interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `custom_market.rs`, `local_market.rs`, `market.rs`, `market_history.rs`, `market_location.rs`, `market_reference.rs`, `market_segment.rs`, `market_session.rs`, `market_status.rs`, `market_type.rs`, `private_market.rs`. The pinned owner design declares `src/markets/mod.rs` at line 389.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Price symbols are aliases tied to venue, unit and valid time; read or redistribution requires approved rights. Source registration alone says nothing about quote validity. Expose only the mapped local interfaces: `custom_market.rs`, `local_market.rs`, `market.rs`, `market_history.rs`, `market_location.rs`, `market_reference.rs`, `market_segment.rs`, `market_session.rs`, `market_status.rs`, `market_type.rs`, `private_market.rs`. Importing the module makes no provider call and records no financial effect. Verify the declared composition of these previously qualified child contracts: `custom_market.rs`, `local_market.rs`, `market.rs`, `market_history.rs`, `market_location.rs`, `market_reference.rs`, `market_segment.rs`, `market_session.rs`, `market_status.rs`, `market_type.rs`, `private_market.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
authorized source inventory and canonical instrument references
   ↓
Src Markets interface composition
   ↓
observation intake and scoped consumers
~~~

# Scalability

No semantic limit is imposed on eligible markets module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AmbiguousInstrument`, `SourceUnqualified`, `UseNotPermitted`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `instrument_id`, `venue_id`, `source_id`, `mapping_revision`, `rights_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Ticker ABC maps to two issuers across venues; omit venue and the system returns ambiguity rather than supplying a price. For this module, compare closure over `custom_market.rs`, `local_market.rs`, `market.rs`, `market_history.rs`, `market_location.rs`, `market_reference.rs`, `market_segment.rs`, `market_session.rs`, `market_status.rs`, `market_type.rs`, `private_market.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
