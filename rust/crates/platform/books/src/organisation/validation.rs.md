<!-- Books validation; planned design only, no implementation claimed. -->

# Ownership

This file owns the validation contract for Books `organisation`. The planned target `src/organisation/validation.rs` appears in the pinned master at source line 650.

# Does not own

This file does not own organisation authority, identity, role grants, ledger posting, Accounting rules, pricing or replication transport; no action dispatch, authority change, live mutation or financial effect.

# Invariants

A collection does not change ownership, inherit a grant, or merge history. Same-owner profile change preserves Book identity; changing legal owner cannot silently attach old debts, stock or grants. For validation, bind the organisation record to a stable scoped reference and effective edition; separate the planned, applied and independently verified states.

# Integration

~~~text
verified Tenancy and Book role references
   ↓
Books validation
   ↓
scoped Book lifecycle and readers
~~~

# Scalability

No semantic limit is imposed on eligible validation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OwnershipConflict`, `GrantUnverified`, `RelationMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `book_id`, `organisation_ref`, `member_ref`, `relation_revision`, `authority_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A Hustle Book changes profile for the same owner and retains its history; a new Company gets a separate Book and no automatic transfer of assets, debts or membership. Separately verify this validation read model reports unavailable rather than making an unqualified owner result appear complete.

## As built, 2027-01-02

Built in `validation.rs`. Tested by `a_link_that_moves_an_owner_is_refused`.
