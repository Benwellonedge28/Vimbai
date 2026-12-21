# Ownership

This file owns the scenario valuation contract for Valuation `benches`. The planned target `benches/scenario_valuation.rs` appears in the [pinned master](../VALUATION-DESIGN.md) at pinned source line 1349.

# Does not own

This file does not own source market observations, general numerical primitives, Accounting recognition, ledger posting, asset custody or execution of transactions.

# Invariants

Offline or replayed valuation is recalculated only under a new explicit basis; preserve exact decimal output and historical provenance, with no authority restored from cache. Isolate synthetic inputs for scenario valuation; pin an expected result and check that no owner state changes. Benchmark timing alone is not fixture acceptance.

Record base, downside and unsupported scenarios independently; bench speed cannot substitute for scenario completeness.

# Integration

```text
frozen historical request, edition history and original computation IDs
   ↓
scenario valuation
   ↓
read-only replay and review
```

Preserve original scoped source and exact evidence; assumed inputs, sourced observations, computed values and independently verified financial effects are distinct.

# Scalability

No semantic limit is imposed on eligible scenario valuation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ReplayBasisMismatch`, `EditionUnavailable`, `ScopeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `as_of`, `evidence_revision`, `operation_id`, `time_basis`, `cursor`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Expect USD100 base and USD80 downside in a synthetic fixture, both identified as estimates. An unavailable third scenario remains not qualified irrespective of timing.

Shared acceptance context: Apply [V05](../VALUATION-ACCEPTANCE-166.md#v05) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
