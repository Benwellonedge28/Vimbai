# Ownership

This file owns the diagnostic contract for Market Data `diagnostics`. The planned target `src/diagnostics/diagnostic.rs` appears in the [pinned master](../../MARKET-DATA-DESIGN.md) at source line 1061.

# Does not own

This file does not own valuation, accounting, identity, trading execution, custody or transport implementation. It does not manufacture missing quotes.

# Invariants

A late correction creates a new as-of view without altering old report inputs; chunk resumption is bounded and respects source rights. Last-known values remain explicitly stale. For diagnostic, retain accepted basis, ordered evidence and quality outcome. Empty input, verified zero, stale data and never-run processing cannot share a result status.

A diagnostic links exact observation revision, stated reason and coverage state without qualifying another source's data.

# Integration

```text
frozen source cursor, policy edition and accepted observation log
   ↓
diagnostic
   ↓
replayable snapshots and stale-aware consumers
```

Preserve original scoped source and exact evidence; assumed inputs, sourced observations, computed values and independently verified financial effects are distinct.

# Scalability

No semantic limit is imposed on eligible diagnostic work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `StaleCursor`, `CutoffMismatch`, `MissingRevision`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `event_time`, `ingested_at`, `as_of`, `revision`, `opaque_cursor`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A missing quote-side diagnostic for provider A cannot alter an identical-valued complete record from B.

Apply [M04](../../MARKET-DATA-ACCEPTANCE-166.md#m04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
