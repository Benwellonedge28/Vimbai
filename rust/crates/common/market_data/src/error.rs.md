# Ownership

This file owns the error contract for Market Data `src`. The planned target `src/error.rs` appears in the [pinned master](../MARKET-DATA-DESIGN.md) at source line 355.

# Does not own

This file does not own valuation, accounting, identity, trading execution, custody or transport implementation. It does not manufacture missing quotes.

# Invariants

Price symbols are aliases tied to venue, unit and valid time; read or redistribution requires approved rights. Source registration alone says nothing about quote validity. For error, bind the src record to its subject scope, typed units, source edition and business cutoff. Missing or conflicting input remains unqualified.

Return stable scoped missing-observation and invalid-convention reasons without inserting default quote data.

# Integration

```text
authorized source inventory and canonical instrument references
   ↓
error
   ↓
observation intake and scoped consumers
```

Preserve original scoped source and exact evidence; assumed inputs, sourced observations, computed values and independently verified financial effects are distinct.

# Scalability

No semantic limit is imposed on eligible error work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AmbiguousInstrument`, `SourceUnqualified`, `UseNotPermitted`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `instrument_id`, `venue_id`, `source_id`, `mapping_revision`, `rights_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Unsupported symbol S and a malformed unit request produce distinct errors and no normalized quote.

Apply [M01](../MARKET-DATA-ACCEPTANCE-166.md#m01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
