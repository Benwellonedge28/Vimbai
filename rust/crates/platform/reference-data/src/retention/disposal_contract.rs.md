# Ownership

This file owns the disposal contract contract for Reference Data `retention`. The planned target `src/retention/disposal_contract.rs` appears in the [pinned master](../../REFERENCE-DATA-DESIGN.md) at pinned source line 1848.

# Does not own

This file does not own Common numerical or calendar semantics, statutory legal interpretations, accounting standards decisions, market observations, Book permissions or cache storage.

# Invariants

Distinguish effective time from observation time. Corrections create successor revisions and preserve as-reported history; ambiguous or absent knowledge cannot return defaults. For disposal contract, link the retention record to its original source edition, scope and cutoff. Incomplete evidence may not become a qualified read or published edition.

Consume authoritative approved retention state, scoped expiry and applied deletion receipt; disposal requests cannot rewrite historical published outputs.

# Integration

```text
qualified activated editions and business-time queries
   ↓
disposal contract
   ↓
reproducible lookup consumers
```

Preserve original scoped source and exact evidence; observed, qualified, cached or staged, active, and independently authoritative are distinct.

# Scalability

No semantic limit is imposed on eligible disposal contract work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CutoffUnknown`, `EffectiveIntervalConflict`, `UnresolvedRecord`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `record_id`, `valid_from`, `recorded_at`, `as_of`, `edition`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Request removal of eligible synthetic expired artifact and preserve outcome pending until explicit owner receipt. Artifact on hold remains retained with no delete attempt.

Original acceptance context: Apply [R04](../../REFERENCE-DATA-ACCEPTANCE-170.md#r04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
