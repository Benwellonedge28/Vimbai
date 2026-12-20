<!-- Projects reference data snapshot contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed `context/reference_data_snapshot.rs` boundary inside Projects. Its corresponding implementation path is `src/context/reference_data_snapshot.rs`.

# Does not own

This file does not own policy decisions from external authorities, Money arithmetic, Accounting recognition, Ledger posting, or other domains’ resource commitments. Resolve scope using authoritative references, not the potentially untrusted payload object; no actions or permissions are applied by this read model; no external dispatch, physical control, or financial effect.

# Invariants

Pin calendars, units and reference data edition rather than reading latest during replay. Resolve scope using authoritative references, not the potentially untrusted payload object.

# Integration

~~~text
verified Book, Identity and Access Control inputs
   ↓
Projects reference data snapshot contract
   ↓
Projects command and scoped query handlers
~~~

# Scalability

No semantic limit is imposed on valid Projects records. Use configurable operational work budgets, scoped pages or resumable batches; never turn a partial result into an authoritative complete one.

# Determinism

Keep injected time, applicable editions and source ordering stable across replay. When clocks tie, use authoritative revision ordering then stable IDs, not arrival order.

# Resource safety

Use safe Rust. Own bounded temporary allocations and release them on cancellation. Pause/resume with the original verified binding rather than snapshotting authority credentials.

# Errors

Model at least ScopeMismatch / AuthorityUnavailable. For unknown outcomes, retain the original operation identity and seek authoritative status rather than sending a new effect.

# Serialization

Use an explicit schema version and carry `actor_ref, tenant_id, book_id, project_id, effective_at, policy_revision` as applicable. Treat absent, withheld, zero and invalid values independently.

# Testing

**Proposed; NotRun.** Same display project name in two Books with expired policy revision: protected project command cannot reveal alternate scope data or fall back to stale approval. Verify the reference data snapshot result tracks its own scoped evidence; an unavailable owner result stays unresolved.
