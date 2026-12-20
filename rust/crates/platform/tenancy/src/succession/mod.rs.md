<!-- Src Succession interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `approval_binding.rs`, `evidence_binding.rs`, `succession_history.rs`, `succession_plan.rs`, `succession_reference.rs`, `succession_status.rs`, `succession_validation.rs`, `successor_reference.rs`. The pinned owner design declares `src/succession/mod.rs` at line 726.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Record invitation created, opened, accepted and active membership separately. For protected access to organisation-owned Books require active organisation authority; do not upgrade the ordinary legacy Book fallback into protected access. Expose only these mapped local interfaces: `approval_binding.rs`, `evidence_binding.rs`, `succession_execution.rs`, `succession_history.rs`, `succession_plan.rs`, `succession_reference.rs`, `succession_request.rs`, `succession_status.rs`, `succession_validation.rs`, `successor_reference.rs`. Importing the module changes no authority or durable state. Verify the declared composition of these previously qualified child contracts: `approval_binding.rs`, `evidence_binding.rs`, `succession_history.rs`, `succession_plan.rs`, `succession_reference.rs`, `succession_status.rs`, `succession_validation.rs`, `successor_reference.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
current organisation membership and approved Book scope change
   ↓
Src Succession interface composition
   ↓
access decision consumers and Book registry
~~~

# Scalability

No semantic limit is imposed on eligible succession module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MembershipInactive`, `ReviewRequired`, `OwnershipConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `book_id`, `organisation_id`, `subject_id`, `invitation_state`, `membership_revision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A revoked organisation member has a legacy active Book row. Preserve ordinary legacy behavior, but deny protected ledger access and ensure opening a link alone never activates a membership. For this module, compare closure over `approval_binding.rs`, `evidence_binding.rs`, `succession_history.rs`, `succession_plan.rs`, `succession_reference.rs`, `succession_status.rs`, `succession_validation.rs`, `successor_reference.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
