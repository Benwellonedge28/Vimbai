<!-- Projects policy version contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed `policies/policy_version.rs` boundary inside Projects. Its corresponding implementation path is `src/policies/policy_version.rs`.

# Does not own

This file does not own policy decisions from external authorities, Money arithmetic, Accounting recognition, Ledger posting, or other domains’ resource commitments. Unknown or expired policy cannot qualify protected actions; no actions or permissions are applied by this read model; no external dispatch, physical control, or financial effect.

# Invariants

Order effective editions explicitly, preserve revocations and retain prior editions for historical qualification. Unknown or expired policy cannot qualify protected actions.

# Integration

~~~text
governing policy owner and operation context
   ↓
Projects policy version contract
   ↓
Projects decision adapter
~~~

# Scalability

No semantic limit is imposed on valid Projects records. Use configurable operational work budgets, scoped pages or resumable batches; never turn a partial result into an authoritative complete one.

# Determinism

Keep injected time, applicable editions and source ordering stable across replay. When clocks tie, use authoritative revision ordering then stable IDs, not arrival order.

# Resource safety

Use safe Rust. Own bounded temporary allocations and release them on cancellation. Pause/resume with the original verified binding rather than snapshotting authority credentials.

# Errors

Model at least PolicyUnavailable / ApprovalRequired. For unknown outcomes, retain the original operation identity and seek authoritative status rather than sending a new effect.

# Serialization

Use an explicit schema version and carry `policy_ref, revision, effective_interval, request_scope` as applicable. Treat absent, withheld, zero and invalid values independently.

# Testing

**Proposed; NotRun.** Same display project name in two Books with expired policy revision: protected project command cannot reveal alternate scope data or fall back to stale approval. Verify the policy version result tracks its own scoped evidence; an unavailable owner result stays unresolved.
