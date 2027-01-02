<!-- Src Membership interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `access_context.rs`, `compatibility.rs`, `invitation_request.rs`, `invitation_status.rs`, `membership_reference.rs`, `membership_view.rs`, `participants.rs`. The pinned owner design declares `src/membership/mod.rs` at line 673.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

A collection does not change ownership, inherit a grant, or merge history. Same-owner profile change preserves Book identity; changing legal owner cannot silently attach old debts, stock or grants. Expose only these mapped local interfaces: `access_context.rs`, `compatibility.rs`, `invitation_request.rs`, `invitation_status.rs`, `key_delivery.rs`, `membership_reference.rs`, `membership_view.rs`, `participants.rs`. Importing the module changes no authority or durable state. Verify the declared composition of these previously qualified child contracts: `access_context.rs`, `compatibility.rs`, `invitation_request.rs`, `invitation_status.rs`, `membership_reference.rs`, `membership_view.rs`, `participants.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
verified Tenancy and Book role references
   ↓
Src Membership interface composition
   ↓
scoped Book lifecycle and readers
~~~

# Scalability

No semantic limit is imposed on eligible membership module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OwnershipConflict`, `GrantUnverified`, `RelationMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `book_id`, `organisation_ref`, `member_ref`, `relation_revision`, `authority_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A Hustle Book changes profile for the same owner and retains its history; a new Company gets a separate Book and no automatic transfer of assets, debts or membership. For this module, compare closure over `access_context.rs`, `compatibility.rs`, `invitation_request.rs`, `invitation_status.rs`, `membership_reference.rs`, `membership_view.rs`, `participants.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

## As built, 2027-01-02

Built in `mod.rs`.
