<!-- Resolution; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed `policies/resolution.rs` boundary inside Projects. The pinned owner design declares `src/policies/resolution.rs` at line 669.

# Does not own

This file does not own policy decisions from external authorities, Money arithmetic, Accounting recognition, Ledger posting, or other domains’ resource commitments. Unknown or expired policy cannot qualify protected actions.

# Invariants

Policy resolution keeps pinned applicable edition, explicit conflicts and missing evidence separate without defaulting to approval. Never infer allow from unavailable authority; clock and rule precedence are explicit. Unknown or expired policy cannot qualify protected actions.

# Integration

~~~text
governing policy owner and operation context
   ↓
Resolution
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

**Proposed; NotRun.** Archived integration scenario: NotRun. Same display project name in two Books with expired policy revision: protected project command cannot reveal alternate scope data or fall back to stale approval. Isolated module check: Two compatible-looking editions overlap on the same scope; without a qualified tie-break report conflict and no automatic decision.
