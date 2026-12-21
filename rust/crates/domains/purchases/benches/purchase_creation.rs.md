# Ownership

This file owns the purchase creation contract for Purchases `benches`. The planned target `benches/purchase_creation.rs` appears in the [pinned master](../PURCHASES-DESIGN.md) at source line 3199.

Exact planned placement: [pinned master](../PURCHASES-DESIGN.md) at source line 3199; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Inventory acceptance, bank movement, Accounts Payable recognition, ledger posting or authoritative supplier identity.

# Invariants

Verify accepted units and price basis separately, including partial and unknown results. Bench schedules do not prove qualification; avoid live suppliers or processors. Use synthetic purchase creation fixtures, verify exact expected outcome and no unintended writes. No physical equipment operations, live money effects or external test targets.

Reconciliation rule: Measure inert creation of office stationery purchase drafts using explicit IDs and retain requested items independently from any issued order receipt.

# Integration

```text
isolated purchase fixtures and sanitized observations
   ↓
purchase creation
   ↓
compatibility and evidence review
```

Preserve original scoped source and exact evidence; observed, staged, reviewed, restored or applied, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible purchase creation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `FixtureUnavailable`, `NotRun`, `AmountMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `fixture_id`, `exact_expected_amount`, `result_status`, `checkpoint`, `evidence_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Stage 1000 synthetic notebook drafts each referencing one item and replay 12; assert 1000 unique drafts, no order issuance receipts and 12 same-ID replays.

Apply [P04](../PURCHASES-ACCEPTANCE-176.md#p04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
