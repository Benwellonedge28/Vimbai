<!-- Src Events interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `benefit_triggered.rs`, `claim_approved.rs`, `claim_assessed.rs`, `claim_denied.rs`, `claim_filed.rs`, `claim_reopened.rs`, `claim_settled.rs`, `insurance_event.rs`, `policy_amended.rs`, `policy_issued.rs`, `policy_lapsed.rs`, `policy_renewed.rs`, `policy_terminated.rs`, `premium_due.rs`, `premium_received_reference.rs`, `recovery_confirmed.rs`, `reinsurance_cession_created.rs`. The pinned owner design declares `src/events/mod.rs` at line 1090.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Resolve uncertain writes by original operation; verify scoped record mappings before cutover, not just counts. Expose only mapped local interfaces: `benefit_triggered.rs`, `claim_approved.rs`, `claim_assessed.rs`, `claim_denied.rs`, `claim_filed.rs`, `claim_reopened.rs`, `claim_settled.rs`, `insurance_event.rs`, `policy_amended.rs`, `policy_issued.rs`, `policy_lapsed.rs`, `policy_renewed.rs`, `policy_terminated.rs`, `premium_due.rs`, `premium_received_reference.rs`, `recovery_confirmed.rs`, `reinsurance_cession_created.rs`. Importing the module does not advance a business state. Verify the declared composition of these previously qualified child contracts: `benefit_triggered.rs`, `claim_approved.rs`, `claim_assessed.rs`, `claim_denied.rs`, `claim_filed.rs`, `claim_reopened.rs`, `claim_settled.rs`, `insurance_event.rs`, `policy_amended.rs`, `policy_issued.rs`, `policy_lapsed.rs`, `policy_renewed.rs`, `policy_terminated.rs`, `premium_due.rs`, `premium_received_reference.rs`, `recovery_confirmed.rs`, `reinsurance_cession_created.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
durable legacy and current operation evidence
   ↓
Src Events interface composition
   ↓
qualification and corrective review
~~~

# Scalability

No semantic limit is imposed on eligible events module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnresolvedOperation`, `SourceLinkMismatch`, `UnsupportedLegacyState`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `original_operation_id`, `source_revision`, `checkpoint`, `effect_receipt_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. At restart after a claim decision write but before response, recover the existing decision once. Migration retaining counts but changing beneficiary links is blocked. For this module, compare closure over `benefit_triggered.rs`, `claim_approved.rs`, `claim_assessed.rs`, `claim_denied.rs`, `claim_filed.rs`, `claim_reopened.rs`, `claim_settled.rs`, `insurance_event.rs`, `policy_amended.rs`, `policy_issued.rs`, `policy_lapsed.rs`, `policy_renewed.rs`, `policy_terminated.rs`, `premium_due.rs`, `premium_received_reference.rs`, `recovery_confirmed.rs`, `reinsurance_cession_created.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
