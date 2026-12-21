# Ownership

This file owns the proposed `policies/mod.rs` boundary inside Projects. Its corresponding implementation path is `src/policies/mod.rs`.

Exact repository placement verified against pinned master line 653; planned design only, not implementation evidence.

# Does not own

This file does not own policy decisions from external authorities, Money arithmetic, Accounting recognition, Ledger posting, or other domains’ resource commitments. Unknown or expired policy cannot qualify protected actions.

# Invariants

Expose Projects policy bindings but do not implement global policy decisions. Unknown or expired policy cannot qualify protected actions.

Reconciliation rule: A project policy catalogue distinguishes policy edition, applicability record and independently established owner decisions, with no authority inferred from a catalogue match. Exact direct child interfaces: policy_reference.rs, policy_version.rs, applicability.rs, initiation_policy.rs, approval_policy.rs, planning_policy.rs, scheduling_policy.rs, resource_policy.rs, progress_policy.rs, baseline_policy.rs, change_policy.rs, expenditure_control_reference.rs, quality_policy.rs, handover_policy.rs, closure_policy.rs, resolution.rs.

# Integration

```text
governing policy owner and operation context
   ↓
policies/mod.rs
   ↓
Projects decision adapter
```

Verify the owning scoped ID and edition before evaluating this boundary; preserve existing callers and wire contracts.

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

File-specific proposed acceptance (NotRun): Office refurbishment policy revision A is recorded as superseded by B; historical progress references A and remains unchanged, while B provides no evidence of completed work.

See [R04](../../PROJECTS-FOUNDATIONS-AND-CUTOVER-ACCEPTANCE-116.md#r04). Status: **NotRun**. Assert the invariant above on a qualified fixture and its nearest rejected counterpart, with no work applied outside this boundary.
