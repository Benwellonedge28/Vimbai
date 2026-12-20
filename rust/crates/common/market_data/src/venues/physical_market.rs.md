<!-- Physical market scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the physical market contract for Market Data `venues`. The pinned owner design declares `src/venues/physical_market.rs` at line 409.

# Does not own

This file does not own trade decisions, application mutations, treatment or causal claims, or downstream authoritative posting.

# Invariants

Price symbols are aliases tied to venue, unit and valid time; read or redistribution requires approved rights. Source registration alone says nothing about quote validity. For physical market, bind canonical instrument, quote convention, observed time and original provider edition. Missing sides or source sequence gaps may not masquerade as complete data.

# Integration

~~~text
authorized source inventory and canonical instrument references
   ↓
Physical market scoped evidence
   ↓
observation intake and scoped consumers
~~~

# Scalability

No semantic limit is imposed on eligible physical market work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AmbiguousInstrument`, `SourceUnqualified`, `UseNotPermitted`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `instrument_id`, `venue_id`, `source_id`, `mapping_revision`, `rights_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Record a local market and physical region based on supplied reference; missing precise location remains unqualified without inferring venue from the observed currency.
