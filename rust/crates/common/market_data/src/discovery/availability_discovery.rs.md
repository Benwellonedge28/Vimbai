# Ownership

This file owns the availability discovery contract for Market Data `discovery`. The planned target `src/discovery/availability_discovery.rs` appears in the [pinned master](../../MARKET-DATA-DESIGN.md) at source line 960.

# Does not own

This file does not own valuation, accounting, identity, trading execution, custody or transport implementation. It does not manufacture missing quotes.

# Invariants

Price symbols are aliases tied to venue, unit and valid time; read or redistribution requires approved rights. Source registration alone says nothing about quote validity. For availability discovery, retain accepted basis, ordered evidence and quality outcome. Empty input, verified zero, stale data and never-run processing cannot share a result status.

Source discovery reports registered series, requested scope and evidence freshness separately; registration is not a fresh quote.

# Integration

```text
authorized source inventory and canonical instrument references
   ↓
availability discovery
   ↓
observation intake and scoped consumers
```

Preserve original scoped source and exact evidence; assumed inputs, sourced observations, computed values and independently verified financial effects are distinct.

# Scalability

No semantic limit is imposed on eligible availability discovery work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AmbiguousInstrument`, `SourceUnqualified`, `UseNotPermitted`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `instrument_id`, `venue_id`, `source_id`, `mapping_revision`, `rights_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A registered series has no observation after cutoff C; availability reports stale or absent data rather than a verified price.

Apply [M01](../../MARKET-DATA-ACCEPTANCE-166.md#m01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
