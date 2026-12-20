<!-- Market_Data indicator index contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the indicator index contract for Market Data `registry/indexes`. The planned target `src/registry/indexes/indicator_index.rs` appears in the pinned master at source line 896.

# Does not own

This file does not own valuation, accounting, identity, trading execution, custody or transport implementation. It does not manufacture missing quotes; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Price symbols are aliases tied to venue, unit and valid time; read or redistribution requires approved rights. Source registration alone says nothing about quote validity. For indicator index, bind the registry / indexes record to its subject scope, typed units, source edition and business cutoff. Missing or conflicting input remains unqualified.

# Integration

~~~text
authorized source inventory and canonical instrument references
   ↓
Market_Data indicator index contract
   ↓
observation intake and scoped consumers
~~~

# Scalability

No semantic limit is imposed on eligible indicator index work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AmbiguousInstrument`, `SourceUnqualified`, `UseNotPermitted`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `instrument_id`, `venue_id`, `source_id`, `mapping_revision`, `rights_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Ticker ABC maps to two issuers across venues; omit venue and the system returns ambiguity rather than supplying a price. Verify the indicator index result tracks its own scoped evidence; an unavailable owner result stays unresolved.
