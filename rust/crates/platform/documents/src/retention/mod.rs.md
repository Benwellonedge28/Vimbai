# Ownership

This file owns the `retention/mod` document contract for the approved disposal workflow. Planned source: `rust/crates/platform/documents/src/retention/mod.rs`, listed in the [pinned Documents design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md). This source is not implemented at the pinned commit.

Exact repository placement verified against [pinned master](../../VIMBAI-DOCUMENTS-DESIGN.md) line 894 for `rust/crates/platform/documents/src/retention/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own issuance of permissions, identity, legal advice, provider durability, financial recognition, transport delivery or cryptographic primitives. It uses the owning ports and reports observed results without recreating those authorities.

# Invariants

Expose owner-supplied retention rules without deriving legal requirements or discarding content.

Group qualification: Eligibility and owner-confirmed disposal remain separate.

Reconciliation rule: Expose only policies, schedules, eligibility, exceptions, disposal and evidence descriptors; never equate owner-supplied eligibility record with observed disposal or derive legal requirements.

Exact direct planned child contracts: `disposal.rs.md`, `eligibility.rs.md`, `evidence.rs.md`, `exceptions.rs.md`, `policies.rs.md`, `schedules.rs.md`.

# Integration

```text
document edition and configured retention facts
   ↓
rust/crates/platform/documents/src/retention/mod.rs
   ↓
approved disposal workflow
```

Logical roles: RuleEdition, HoldDecision, DispositionId, ProviderOutcome. These are contract roles, not existing signatures or data types at this pin.

# Scalability

No semantic limit is imposed on eligible scoped `retention` records. Use named limits on input, fan-out or in-flight work and return actual observed coverage, not a silently truncated result.

# Determinism

Pin immutable versions, authorized selection, locale or rendering profile when applicable, and a stable key order. Replay from the same allowed inputs must preserve typed results and safely report changed authority.

# Resource safety

Use Safe Rust and bounded processing with explicit cancellation. Release scoped temporary buffers, cursors, staged resources and permits after every outcome. Do not treat disposal of transient work as confirmed rollback of any durable owner side effect.

# Errors

Distinguish unavailable required evidence, invalid or unsupported input, scope mismatch and incomplete coverage. For this module, a failed condition in its invariant prevents qualification; if an owner change is uncertain, reconcile the original operation rather than infer rollback.

# Serialization

Carry RuleEdition, HoldDecision, DispositionId, ProviderOutcome with schema version, scoped stable references and actual evidence grade. Use only authorized fields. Preserve missing, redacted or unsupported values separately from explicit zero/null.

# Testing

File-specific proposed acceptance (NotRun): Given a synthetic six-child catalogue with eligibility supplied Eligible and disposal outcome Unknown, retain six descriptors and both statuses without changing content or evaluating actual legal requirements.

Case trace: [VIMBAI-DOCUMENTS-DESIGN.md](../../VIMBAI-DOCUMENTS-DESIGN.md) / DOC101-07.

[DOC101-07 acceptance](../../VIMBAI-DOCUMENTS-DESIGN.md) (NotRun). Cover this file’s exact invariant with qualifying and failing fixtures, checking typed result, scope/edition, and any actual owner outcome rather than a display status.
