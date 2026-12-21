# Ownership

This file owns the `retention/disposal` document contract for the approved disposal workflow. Planned source: `rust/crates/platform/documents/src/retention/disposal.rs`, listed in the [pinned Documents design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md). This source is not implemented at the pinned commit.

Exact repository placement verified against [pinned master](../../VIMBAI-DOCUMENTS-DESIGN.md) line 899 for `rust/crates/platform/documents/src/retention/disposal.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own issuance of permissions, identity, legal advice, provider durability, financial recognition, transport delivery or cryptographic primitives. It uses the owning ports and reports observed results without recreating those authorities.

# Invariants

Separate eligible, requested, committed disposal and verified absence; read back owner result under original operation.

Group qualification: Eligibility and owner-confirmed disposal remain separate.

Reconciliation rule: A disposal evidence record preserves separately owner-supplied eligibility, request status, durable disposal result and absence observation; a candidate identifier is never itself an absence result.

# Integration

```text
document edition and configured retention facts
   ↓
rust/crates/platform/documents/src/retention/disposal.rs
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

File-specific proposed acceptance (NotRun): Compare synthetic eligible record D1 whose result is Unknown and D2 with supplied owner result Committed but absence Unknown; preserve all stages and do not delete or examine actual data.

Case trace: [VIMBAI-DOCUMENTS-DESIGN.md](../../VIMBAI-DOCUMENTS-DESIGN.md) / DOC101-07.

[DOC101-07 acceptance](../../VIMBAI-DOCUMENTS-DESIGN.md) (NotRun). Cover this file’s exact invariant with qualifying and failing fixtures, checking typed result, scope/edition, and any actual owner outcome rather than a display status.
