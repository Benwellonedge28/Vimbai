<!-- Bulk purchase requirements; planned design only, no implementation claimed. -->

# Ownership

This file owns the bulk purchase requirements contract for Purchases `performance`. The pinned owner design declares `src/performance/bulk_purchase_requirements.rs` at line 2831.

# Does not own

This file does not own Inventory acceptance, bank movement, Accounts Payable recognition, ledger posting or authoritative supplier identity.

# Invariants

Verify accepted units and price basis separately, including partial and unknown results. Bench schedules do not prove qualification; avoid live suppliers or processors. For bulk purchase requirements, carry performance data with immutable identity, effective scope and version. Evidence from each owner advances only its own outcome.

# Integration

~~~text
isolated purchase fixtures and sanitized observations
   ↓
Bulk purchase requirements
   ↓
compatibility and evidence review
~~~

# Scalability

No semantic limit is imposed on eligible bulk purchase requirements work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `FixtureUnavailable`, `NotRun`, `AmountMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `fixture_id`, `exact_expected_amount`, `result_status`, `checkpoint`, `evidence_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Fixture with partial inspection and missing tax basis reports an explicit unresolved amount, not a qualified posted invoice. For bulk purchase requirements, run the following synthetic assertion without contacting real owners or providers: Give two revisions identical totals but different qualified source rows. Replay the original cut without mixing rows from the newer cut.
