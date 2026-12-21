<!-- Src Verification interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `claim_verification.rs`, `coverage_verification.rs`, `historical_verification.rs`, `policy_verification.rs`, `premium_verification.rs`, `reinsurance_verification.rs`, `reproducibility.rs`, `settlement_verification.rs`. The pinned owner design declares `src/verification/mod.rs` at line 1260.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Resolve uncertain writes by original operation; verify scoped record mappings before cutover, not just counts. Expose only mapped local interfaces: `actuarial_result_verification.rs`, `claim_verification.rs`, `coverage_verification.rs`, `historical_verification.rs`, `policy_verification.rs`, `premium_verification.rs`, `reinsurance_verification.rs`, `reproducibility.rs`, `settlement_verification.rs`. Importing the module does not advance a business state. Verify the declared composition of these previously qualified child contracts: `claim_verification.rs`, `coverage_verification.rs`, `historical_verification.rs`, `policy_verification.rs`, `premium_verification.rs`, `reinsurance_verification.rs`, `reproducibility.rs`, `settlement_verification.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
durable legacy and current operation evidence
   ↓
Src Verification interface composition
   ↓
qualification and corrective review
~~~

# Scalability

No semantic limit is imposed on eligible verification module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnresolvedOperation`, `SourceLinkMismatch`, `UnsupportedLegacyState`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `original_operation_id`, `source_revision`, `checkpoint`, `effect_receipt_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. At restart after a claim decision write but before response, recover the existing decision once. Migration retaining counts but changing beneficiary links is blocked. For this module, compare closure over `claim_verification.rs`, `coverage_verification.rs`, `historical_verification.rs`, `policy_verification.rs`, `premium_verification.rs`, `reinsurance_verification.rs`, `reproducibility.rs`, `settlement_verification.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
