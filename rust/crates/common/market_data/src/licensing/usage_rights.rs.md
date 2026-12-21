# Ownership

This file owns the usage rights contract for Market Data `licensing`. The planned target `src/licensing/usage_rights.rs` appears in the [pinned master](../../MARKET-DATA-DESIGN.md) at source line 998.

# Does not own

This file does not own valuation, accounting, identity, trading execution, custody or transport implementation. It does not manufacture missing quotes.

# Invariants

Price symbols are aliases tied to venue, unit and valid time; read or redistribution requires approved rights. Source registration alone says nothing about quote validity. For usage rights, bind the licensing record to its subject scope, typed units, source edition and business cutoff. Missing or conflicting input remains unqualified.

Tie the supplied usage rights record to specific data scope and provider edition rather than extending it to other series.

# Integration

```text
authorized source inventory and canonical instrument references
   ↓
usage rights
   ↓
observation intake and scoped consumers
```

Preserve original scoped source and exact evidence; assumed inputs, sourced observations, computed values and independently verified financial effects are distinct.

# Scalability

No semantic limit is imposed on eligible usage rights work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AmbiguousInstrument`, `SourceUnqualified`, `UseNotPermitted`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `instrument_id`, `venue_id`, `source_id`, `mapping_revision`, `rights_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): An internal-use reference covers series A only; a same-named B remains without qualified usage evidence.

Apply [M01](../../MARKET-DATA-ACCEPTANCE-166.md#m01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
