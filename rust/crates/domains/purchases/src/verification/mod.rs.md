<!-- Src Verification interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `acceptance_verification.rs`, `adjustment_verification.rs`, `document_verification.rs`, `financial_reference_verification.rs`, `independent_verification.rs`, `invariant_verification.rs`, `inventory_reference_verification.rs`, `matching_verification.rs`, `payable_reference_verification.rs`, `purchase_verification.rs`, `quantity_verification.rs`, `recovery_verification.rs`, `return_verification.rs`. The pinned owner design declares `src/verification/mod.rs` at line 2852.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Verify accepted units and price basis separately, including partial and unknown results. Bench schedules do not prove qualification; avoid live suppliers or processors. Expose the mapped local interfaces: `acceptance_verification.rs`, `adjustment_verification.rs`, `document_verification.rs`, `financial_reference_verification.rs`, `independent_verification.rs`, `invariant_verification.rs`, `inventory_reference_verification.rs`, `matching_verification.rs`, `payable_reference_verification.rs`, `purchase_verification.rs`, `quantity_verification.rs`, `recovery_verification.rs`, `return_verification.rs`. Loading a module does not activate permissions or change durable state. Verify the declared composition of these previously qualified child contracts: `acceptance_verification.rs`, `adjustment_verification.rs`, `document_verification.rs`, `financial_reference_verification.rs`, `independent_verification.rs`, `invariant_verification.rs`, `inventory_reference_verification.rs`, `matching_verification.rs`, `payable_reference_verification.rs`, `purchase_verification.rs`, `quantity_verification.rs`, `recovery_verification.rs`, `return_verification.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
isolated purchase fixtures and sanitized observations
   ↓
Src Verification interface composition
   ↓
compatibility and evidence review
~~~

# Scalability

No semantic limit is imposed on eligible verification module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `FixtureUnavailable`, `NotRun`, `AmountMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `fixture_id`, `exact_expected_amount`, `result_status`, `checkpoint`, `evidence_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Fixture with partial inspection and missing tax basis reports an explicit unresolved amount, not a qualified posted invoice. For this module, compare closure over `acceptance_verification.rs`, `adjustment_verification.rs`, `document_verification.rs`, `financial_reference_verification.rs`, `independent_verification.rs`, `invariant_verification.rs`, `inventory_reference_verification.rs`, `matching_verification.rs`, `payable_reference_verification.rs`, `purchase_verification.rs`, `quantity_verification.rs`, `recovery_verification.rs`, `return_verification.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
