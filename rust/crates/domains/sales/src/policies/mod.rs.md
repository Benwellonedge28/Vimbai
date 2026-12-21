<!-- Src Policies interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `acceptance_requirements.rs`, `applicability.rs`, `approval_requirements.rs`, `availability_requirements.rs`, `credit_requirements.rs`, `customer_requirements.rs`, `exceptions.rs`, `fulfilment_requirements.rs`, `order_requirements.rs`, `policy.rs`, `policy_reference.rs`, `policy_version.rs`, `pricing_requirements.rs`, `resolution.rs`, `return_requirements.rs`, `sales_method.rs`, `warranty_requirements.rs`. The pinned owner design declares `src/policies/mod.rs` at line 698.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Export stable approved interfaces for `acceptance_requirements.rs`, `applicability.rs`, `approval_requirements.rs`, `availability_requirements.rs`, `credit_requirements.rs`, `customer_requirements.rs`, `exceptions.rs`, `fulfilment_requirements.rs`, `order_requirements.rs`, `policy.rs`, `policy_reference.rs`, `policy_version.rs`, `pricing_requirements.rs`, `resolution.rs`, `return_requirements.rs`, `sales_method.rs`, `warranty_requirements.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Verify the declared composition of these previously qualified child contracts: `acceptance_requirements.rs`, `applicability.rs`, `approval_requirements.rs`, `availability_requirements.rs`, `credit_requirements.rs`, `customer_requirements.rs`, `exceptions.rs`, `fulfilment_requirements.rs`, `order_requirements.rs`, `policy.rs`, `policy_reference.rs`, `policy_version.rs`, `pricing_requirements.rs`, `resolution.rs`, `return_requirements.rs`, `sales_method.rs`, `warranty_requirements.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified Sales and neighboring policy authority inputs
   ↓
Src Policies interface composition
   ↓
Sales eligibility and approval checks
~~~

# Scalability

No semantic limit is imposed on valid Sales records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by effective date, precedence and version. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for policy/version, authority, conditions, applicable scope and review status. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Six Books, one workflow. Apply profile defaults in Personal, Household, Community, Hustle, Sole Trader and Company while using the same canonical order ID, version and guard semantics. A profile change never grants authority. A stale approval or missing applicable independent policy blocks mutation. Hustle can capture provisionally offline without company registration. For this module, compare closure over `acceptance_requirements.rs`, `applicability.rs`, `approval_requirements.rs`, `availability_requirements.rs`, `credit_requirements.rs`, `customer_requirements.rs`, `exceptions.rs`, `fulfilment_requirements.rs`, `order_requirements.rs`, `policy.rs`, `policy_reference.rs`, `policy_version.rs`, `pricing_requirements.rs`, `resolution.rs`, `return_requirements.rs`, `sales_method.rs`, `warranty_requirements.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
