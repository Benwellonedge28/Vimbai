<!-- Collections / removal; planned design only, no implementation claimed. -->

# Ownership

This file owns the removal contract for Books `collections`. The planned target `src/collections/removal.rs` appears in the [pinned master](../../BOOKS-DESIGN.md) at source line 1099.

# Does not own

This file does not own organisation authority, identity, role grants, ledger posting, Accounting rules, pricing or replication transport. No protected effect is executed here.

# Invariants

A collection does not change ownership, inherit a grant, or merge history. Same-owner profile change preserves Book identity; changing legal owner cannot silently attach old debts, stock or grants. For removal, bind the collections record to a stable scoped reference and effective edition; separate the planned, applied and independently verified states. Only original scoped Book evidence qualifies history; it cannot enable sync, activate a writer, or change access.

# Integration

~~~text
verified Tenancy and Book role references
   ↓
Collections / removal
   ↓
scoped Book lifecycle and readers
~~~

# Scalability

No semantic limit is imposed on eligible removal work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OwnershipConflict`, `GrantUnverified`, `RelationMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `book_id`, `organisation_ref`, `member_ref`, `relation_revision`, `authority_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/collections/removal.rs, use an isolated fixture for this contract: For removal, bind the collections record to a stable scoped reference and effective edition; separate the planned, applied and independently verified states. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.

## As built, 2027-01-02

Built in `removal.rs`. Tested by `removal_takes_it_out_of_the_collection_only`.
