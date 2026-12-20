<!-- Invoice Matching evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the invoice matching contract for Purchases `benches`. The pinned owner design declares `benches/invoice_matching.rs` at line 3203.

# Does not own

This file does not own Inventory acceptance, bank movement, Accounts Payable recognition, ledger posting or authoritative supplier identity.

# Invariants

Measure evaluation throughput separately from verified matching, without hiding incomplete lines.

# Integration

~~~text
isolated purchase fixtures and sanitized observations
   ↓
Invoice Matching evidence boundary
   ↓
compatibility and evidence review
~~~

# Scalability

No semantic limit is imposed on eligible invoice matching work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `FixtureUnavailable`, `NotRun`, `AmountMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `fixture_id`, `exact_expected_amount`, `result_status`, `checkpoint`, `evidence_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** **NotRun.** Fixture with partial inspection and missing tax basis reports an explicit unresolved amount, not a qualified posted invoice. Proposed boundary test: Nine qualified lines and one missing tax basis are ten evaluated, nine qualified and one unresolved.
