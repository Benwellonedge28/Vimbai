<!-- Src Changes Withdrawal interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `compulsory_withdrawal.rs`, `dispute_binding.rs`, `expulsion_conditions.rs`, `voluntary_withdrawal.rs`, `withdrawal_completion.rs`. The pinned owner design declares `src/changes/withdrawal/mod.rs` at line 977.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Receipt or valuation does not confer title; apply only the approved scope at valid time. Prior edition and pending disputes stay visible. Expose the mapped local interfaces: `compulsory_withdrawal.rs`, `dispute_binding.rs`, `expulsion_conditions.rs`, `voluntary_withdrawal.rs`, `withdrawal_completion.rs`. Merely importing the module performs no persistence, notification or payment. Verify the declared composition of these previously qualified child contracts: `compulsory_withdrawal.rs`, `dispute_binding.rs`, `expulsion_conditions.rs`, `voluntary_withdrawal.rs`, `withdrawal_completion.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved partner event and valuation references
   ↓
Src Changes Withdrawal interface composition
   ↓
partner registry, Accounting and successor review
~~~

# Scalability

No semantic limit is imposed on eligible changes / withdrawal module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `InterestRevisionConflict`, `ValuationUnqualified`, `SuccessionAuthorityMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `change_id`, `interest_revision`, `effective_interval`, `valuation_ref`, `affected_partner_set`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A valuation supports new terms on July 1 but the proposed transfer lacks approval; the June and July effective partner ledgers retain prior ownership and the proposal remains pending. For this module, compare closure over `compulsory_withdrawal.rs`, `dispute_binding.rs`, `expulsion_conditions.rs`, `voluntary_withdrawal.rs`, `withdrawal_completion.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
