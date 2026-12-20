<!-- Purchases reconciliation workload contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the reconciliation workload contract for Purchases `performance`. The planned target `src/performance/reconciliation_workload.rs` appears in the pinned master at source line 2834.

# Does not own

This file does not own Inventory acceptance, bank movement, Accounts Payable recognition, ledger posting or authoritative supplier identity; no live communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Verify accepted units and price basis separately, including partial and unknown results. Bench schedules do not prove qualification; avoid live suppliers or processors. For reconciliation workload, retain exact amount and unit, original transaction ID and owner evidence. Match only independently supported quantities/amounts and do not infer commitment from transport

# Integration

~~~text
isolated purchase fixtures and sanitized observations
   ↓
Purchases reconciliation workload contract
   ↓
compatibility and evidence review
~~~

# Scalability

No semantic limit is imposed on eligible reconciliation workload work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect

# Errors

Return `FixtureUnavailable`, `NotRun`, `AmountMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved

# Serialization

Version `fixture_id`, `exact_expected_amount`, `result_status`, `checkpoint`, `evidence_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ

# Testing

**Proposed; NotRun.** Rev176 named scenario (NotRun): Fixture with partial inspection and missing tax basis reports an explicit unresolved amount, not a qualified posted invoice. Exercise the archived reconciliation workload invariant under that exact scoped evidence; check unknown and wrong-scope proof independently and record no dependent effect
