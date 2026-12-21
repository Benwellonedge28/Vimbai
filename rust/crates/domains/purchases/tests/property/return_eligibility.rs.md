# Ownership

This file owns the return eligibility verification fixture for Purchases `tests/property`. The planned target `tests/property/return_eligibility.rs` appears in the [pinned master](../../PURCHASES-DESIGN.md) at source line 3165.

Exact planned placement: [pinned master](../../PURCHASES-DESIGN.md) at source line 3165; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Inventory acceptance, bank movement, Accounts Payable recognition, ledger posting or authoritative supplier identity.

# Invariants

Verify accepted units and price basis separately, including partial and unknown results. Bench schedules do not prove qualification; avoid live suppliers or processors. Use synthetic return eligibility fixtures, verify exact expected outcome and no unintended writes. No physical equipment operations, live money effects or external test targets.

Reconciliation rule: Return tests retain original accepted item IDs and quantities and report absent eligibility evidence separately from observed return request.

# Integration

```text
isolated purchase fixtures and sanitized observations
   ↓
return eligibility
   ↓
compatibility and evidence review
```

Preserve original scoped source and exact evidence; observed, staged, reviewed, restored or applied, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible return eligibility work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `FixtureUnavailable`, `NotRun`, `AmountMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `fixture_id`, `exact_expected_amount`, `result_status`, `checkpoint`, `evidence_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): With a synthetic accepted invoice reference covering 7 notebooks and a return request for 3, no return qualification evidence supplied, assert request 3 and qualification unresolved with no stock change.

Apply [P04](../../PURCHASES-ACCEPTANCE-176.md#p04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
