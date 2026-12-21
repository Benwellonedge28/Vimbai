<!-- Src Opportunities module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named opportunities module interfaces, including `closure.rs`, `commercial_activity.rs`, `competing_offer_reference.rs`, `conversion.rs`, `expected_completion.rs`, `expected_value.rs`, `lost_reason.rs`, `opportunity.rs`, `opportunity_revision.rs`, `opportunity_stage.rs`, `probability_input.rs`, `responsible_actor.rs`. The pinned owner design declares `src/opportunities/mod.rs` at line 821.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Export stable approved interfaces for `closure.rs`, `commercial_activity.rs`, `competing_offer_reference.rs`, `conversion.rs`, `expected_completion.rs`, `expected_value.rs`, `lost_reason.rs`, `opportunity.rs`, `opportunity_revision.rs`, `opportunity_stage.rs`, `probability_input.rs`, `responsible_actor.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Expose each previously verified child interface only in its declared role: `closure.rs`, `commercial_activity.rs`, `competing_offer_reference.rs`, `conversion.rs`, `expected_completion.rs`, `expected_value.rs`, `lost_reason.rs`, `opportunity.rs`, `opportunity_revision.rs`, `opportunity_stage.rs`, `probability_input.rs`, `responsible_actor.rs`. Importing the group dispatches no work.

# Integration

~~~text
reviewed inputs and customer facts
   ↓
Src Opportunities module boundary
   ↓
qualified sales pipeline reader
~~~

# Scalability

No semantic limit is imposed on valid Sales records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by opportunity ID and commercial revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for opportunity ID, stage, forecast basis, exact currency and disposition. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Immutable accepted commercial terms. Issue quote V1 at USD 40 and V2 at USD 45. Accept still-valid V1 under exact policy then convert once to one order. Issuing V2 alone must not reprice or convert V1. Expired or wrong-Book versions are rejected. In a synthetic composition fixture, import each previously qualified child (`closure.rs`, `commercial_activity.rs`, `competing_offer_reference.rs`, `conversion.rs`, `expected_completion.rs`, `expected_value.rs`, `lost_reason.rs`, `opportunity.rs`, `opportunity_revision.rs`, `opportunity_stage.rs`, `probability_input.rs`, `responsible_actor.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
