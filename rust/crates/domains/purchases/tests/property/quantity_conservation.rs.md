<!-- Quantity Conservation evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the quantity conservation verification fixture for Purchases `tests/property`. The pinned owner design declares `tests/property/quantity_conservation.rs` at line 3163.

# Does not own

This file does not own Inventory acceptance, bank movement, Accounts Payable recognition, ledger posting or authoritative supplier identity.

# Invariants

Verify accepted units and price basis separately, including partial and unknown results. Bench schedules do not prove qualification; avoid live suppliers or processors. Use synthetic quantity conservation fixtures, verify exact expected outcome and no unintended writes. No physical equipment operations, live money effects or external test targets.

# Integration

~~~text
isolated purchase fixtures and sanitized observations
   ↓
Quantity Conservation evidence boundary
   ↓
compatibility and evidence review
~~~

# Scalability

No semantic limit is imposed on eligible quantity conservation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `FixtureUnavailable`, `NotRun`, `AmountMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `fixture_id`, `exact_expected_amount`, `result_status`, `checkpoint`, `evidence_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** **NotRun.** Fixture with partial inspection and missing tax basis reports an explicit unresolved amount, not a qualified posted invoice. At the quantity conservation boundary, make the original observation incomplete while retaining the prior qualified record. Verify the declared invariant explicitly: Use synthetic quantity conservation fixtures, verify exact expected outcome and no unintended writes. Compare the independent source result, not an inferred write.
