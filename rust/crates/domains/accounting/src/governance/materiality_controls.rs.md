# Ownership

This file owns the `governance/materiality_controls` Accounting contract for the scoped approval or reporting workflow. Planned source: `rust/crates/domains/accounting/src/governance/materiality_controls.rs`, listed in the [pinned Accounting design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/accounting/ACCOUNTING-DESIGN.md). This source is not implemented at the pinned commit.

Exact repository placement verified against [pinned master](../../ACCOUNTING-DESIGN.md) line 1588 for `rust/crates/domains/accounting/src/governance/materiality_controls.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own issuance of permissions, identity, legal advice, provider durability, financial recognition, transport delivery or cryptographic primitives. It uses the owning ports and reports observed results without recreating those authorities.

# Invariants

Apply evidence-backed Accounting thresholds to treatment/disclosure, not exact posting conservation.

Group qualification: Authorisation, segregation and effect proof are separate requirements.

Reconciliation rule: administrative materiality descriptor retains supplied policy edition and threshold basis separate from exact amount record

# Integration

```text
authoritative role evidence and versioned Accounting policy
   ↓
rust/crates/domains/accounting/src/governance/materiality_controls.rs
   ↓
scoped approval or reporting workflow
```

Logical roles: ActorRef, ActionScope, PolicyEdition, EvidenceCoverage. These are contract roles, not existing signatures or data types at this pin.

# Scalability

No semantic limit is imposed on eligible scoped `governance` records. Use named limits on input, fan-out or in-flight work and return actual observed coverage, not a silently truncated result.

# Determinism

Pin immutable versions, authorized selection, locale or rendering profile when applicable, and a stable key order. Replay from the same allowed inputs must preserve typed results and safely report changed authority.

# Resource safety

Use Safe Rust and bounded processing with explicit cancellation. Release scoped temporary buffers, cursors, staged resources and permits after every outcome. Do not treat disposal of transient work as confirmed rollback of any durable owner side effect.

# Errors

Distinguish unavailable required evidence, invalid or unsupported input, scope mismatch and incomplete coverage. For this module, a failed condition in its invariant prevents qualification; if an owner change is uncertain, reconcile the original operation rather than infer rollback.

# Serialization

Carry ActorRef, ActionScope, PolicyEdition, EvidenceCoverage with schema version, scoped stable references and actual evidence grade. Use only authorized fields. Preserve missing, redacted or unsupported values separately from explicit zero/null.

# Testing

File-specific proposed acceptance (NotRun): Two review descriptors share named threshold but differ basis and edition; display separately without adopting either or changing accounting values.

Case trace: [ACCOUNTING-DESIGN.md](../../ACCOUNTING-DESIGN.md) / ACC102-09.

[ACC102-09 acceptance](../../ACCOUNTING-DESIGN.md) (NotRun). Cover this file’s exact invariant with qualifying and failing fixtures, checking typed result, scope/edition, and any actual owner outcome rather than a display status.

## As built, 2027-01-02

Built in `governance/materiality_controls.rs`. Tested by `an_unsupported_threshold_reviews_everything`.
