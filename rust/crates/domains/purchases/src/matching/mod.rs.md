<!-- Src Matching interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `allocation/mod.rs`, `approval.rs`, `exceptions.rs`, `matching_context.rs`, `matching_policy.rs`, `matching_requirement.rs`, `matching_result.rs`, `rematching.rs`, `tolerance.rs`, `verification.rs`. The pinned owner design declares `src/matching/mod.rs` at line 1279.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Export stable approved interfaces for `allocation`, `approval.rs`, `direct`, `exceptions.rs`, `four_way`, `matching_context.rs`, `matching_policy.rs`, `matching_requirement.rs`, `matching_result.rs`, `partial`, `rematching.rs`, `three_way`, `tolerance.rs`, `two_way`, `verification.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Verify the declared composition of these previously qualified child contracts: `allocation/mod.rs`, `approval.rs`, `exceptions.rs`, `matching_context.rs`, `matching_policy.rs`, `matching_requirement.rs`, `matching_result.rs`, `rematching.rs`, `tolerance.rs`, `verification.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved order, receipt, inspection and invoice sources
   ↓
Src Matching interface composition
   ↓
match and qualified exception reviewers
~~~

# Scalability

No semantic limit is imposed on valid Purchases records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by scoped line and stable qualifying allocation revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for order/invoice/receipt IDs, exact price/units, evidence kind and variance. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Discrepant bill and exact price. With accepted 9 units at USD 2.50 and supplier invoice for USD 25.00, only USD 22.50 is supported. Report USD 2.50 variance; held unit cannot qualify without evidence. Equal invoice amount from wrong supplier/Book or incompatible unit still fails, even within numeric tolerance. For this module, compare closure over `allocation/mod.rs`, `approval.rs`, `exceptions.rs`, `matching_context.rs`, `matching_policy.rs`, `matching_requirement.rs`, `matching_result.rs`, `rematching.rs`, `tolerance.rs`, `verification.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
