<!-- Instrument discovery scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the instrument discovery contract for Market Data `discovery`. The pinned owner design declares `src/discovery/instrument_discovery.rs` at line 958.

# Does not own

This file does not own legal interpretation, live provider effects, investment or settlement decisions, or downstream authoritative posting.

# Invariants

Price symbols are aliases tied to venue, unit and valid time; read or redistribution requires approved rights. Source registration alone says nothing about quote validity. For instrument discovery, bind the discovery record to its subject scope, typed units, source edition and business cutoff. Missing or conflicting input remains unqualified.

# Integration

~~~text
authorized source inventory and canonical instrument references
   ↓
Instrument discovery scoped evidence
   ↓
observation intake and scoped consumers
~~~

# Scalability

No semantic limit is imposed on eligible instrument discovery work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AmbiguousInstrument`, `SourceUnqualified`, `UseNotPermitted`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `instrument_id`, `venue_id`, `source_id`, `mapping_revision`, `rights_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A directory contains exact instrument IDs I1 and I2 with the same symbol at distinct venues. Return both candidates for a symbol-only query; a venue-scoped query returns the correct qualified ID.
