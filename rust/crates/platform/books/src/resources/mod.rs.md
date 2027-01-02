<!-- Src Resources module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named resources module interfaces, including `backpressure.rs`, `cancellation.rs`, `degradation.rs`, `hardware_capabilities.rs`, `memory_budget.rs`, `processing_budget.rs`, `storage_budget.rs`, `streaming.rs`, `validation.rs`. The pinned owner design declares `src/resources/mod.rs` at line 1599.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

A collection does not change ownership, inherit a grant, or merge history. Same-owner profile change preserves Book identity; changing legal owner cannot silently attach old debts, stock or grants. Expose only these mapped local interfaces: `backpressure.rs`, `cancellation.rs`, `degradation.rs`, `hardware_capabilities.rs`, `memory_budget.rs`, `processing_budget.rs`, `storage_budget.rs`, `streaming.rs`, `validation.rs`. Importing the module changes no authority or durable state. Expose each previously verified child interface only in its declared role: `backpressure.rs`, `cancellation.rs`, `degradation.rs`, `hardware_capabilities.rs`, `memory_budget.rs`, `processing_budget.rs`, `storage_budget.rs`, `streaming.rs`, `validation.rs`. Importing the group dispatches no work.

# Integration

~~~text
verified Tenancy and Book role references
   ↓
Src Resources module boundary
   ↓
scoped Book lifecycle and readers
~~~

# Scalability

No semantic limit is imposed on eligible resources module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OwnershipConflict`, `GrantUnverified`, `RelationMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `book_id`, `organisation_ref`, `member_ref`, `relation_revision`, `authority_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A Hustle Book changes profile for the same owner and retains its history; a new Company gets a separate Book and no automatic transfer of assets, debts or membership. In a synthetic composition fixture, import each previously qualified child (`backpressure.rs`, `cancellation.rs`, `degradation.rs`, `hardware_capabilities.rs`, `memory_budget.rs`, `processing_budget.rs`, `storage_budget.rs`, `streaming.rs`, `validation.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.

## As built, 2027-01-02

Built in `mod.rs`. Tested by `a_budget_refuses_past_its_limit`.
