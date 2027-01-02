<!-- Ownership / ownership reference; planned design only, no implementation claimed. -->

# Ownership

This file owns the ownership reference contract for Books `ownership`. The planned target `src/ownership/ownership_reference.rs` appears in the [pinned master](../../BOOKS-DESIGN.md) at source line 638.

# Does not own

This file does not own organisation authority, identity, role grants, ledger posting, Accounting rules, pricing or replication transport. No crypto implementation, protected execution or repository change.

# Invariants

A collection does not change ownership, inherit a grant, or merge history. Same-owner profile change preserves Book identity; changing legal owner cannot silently attach old debts, stock or grants. For ownership reference, pin current role, scope, decision edition and effective interval. Attachments, invitations and restored historical rows can never create new authority; deny outcomes disclose no private metadata. Retain history only for the same authoritative Book/owner; creating a separate legal entity never transfers existing history, rights or finances.

# Integration

~~~text
verified Tenancy and Book role references
   ↓
Ownership / ownership reference
   ↓
Authorized internal Book status or evidence consumer; source context: scoped Book lifecycle and readers
~~~

# Scalability

No semantic limit is imposed on eligible ownership reference work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OwnershipConflict`, `GrantUnverified`, `RelationMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `book_id`, `organisation_ref`, `member_ref`, `relation_revision`, `authority_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** On isolated Book fixtures verify a collection does not change ownership, inherit a grant, or merge history. Same-owner profile change preserves Book identity; changing legal owner cannot silently attach old debts, stock or grants. For ownership reference, pin current role, scope, decision edition and effective interval. Attachments, invitations and restored historical rows can never create new authority; deny outcomes disclose no private metadata. A violating edition or mismatched scoped identity cannot change an existing authoritative owner record. Retain history only for the same authoritative Book/owner; creating a separate legal entity never transfers existing history, rights or finances.

## As built, 2027-01-02

Built in `ownership_reference.rs`. Tested by `a_reference_holds_only_for_its_dates`.
