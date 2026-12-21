<!-- Src Privacy interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `diagnostics_redaction.rs`, `metadata_minimisation.rs`. The pinned owner design declares `src/privacy/mod.rs` at line 2099.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Entitlement, visibility, technical availability and current authority are separately evaluated. Denial, stale evidence or outstanding approval cannot be elevated by a paid plan. Expose the mapped local interfaces: `capability_visibility.rs`, `diagnostics_redaction.rs`, `disclosure_policy.rs`, `local_only.rs`, `metadata_minimisation.rs`, `provider_visibility.rs`, `remote_provider_consent.rs`, `sovereignty_constraints.rs`. Importing has no payment, authority, activation or execution side effects. Verify the declared composition of these previously qualified child contracts: `diagnostics_redaction.rs`, `metadata_minimisation.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
separate Monetization facts, access policy and scoped context
   ↓
Src Privacy interface composition
   ↓
owning operation's authority check
~~~

# Scalability

No semantic limit is imposed on eligible privacy module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AuthorityDenied`, `EntitlementMissing`, `ApprovalOutstanding`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `book_id`, `subject_ref`, `entitlement_ref`, `authority_ref`, `decision_edition`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Active premium and ready provider with revoked Book role still cannot act or disclose protected metadata; pending approval does not grant execution. For this module, compare closure over `diagnostics_redaction.rs`, `metadata_minimisation.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
