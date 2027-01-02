# Ownership

This file owns the `facts/types/mod` Accounting contract for the fact-to-intent resolver. Planned source: `rust/crates/domains/accounting/src/facts/types/mod.rs`, listed in the [pinned Accounting design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/accounting/ACCOUNTING-DESIGN.md). This source is not implemented at the pinned commit.

Exact repository placement verified against [pinned master](../../../ACCOUNTING-DESIGN.md) line 606 for `rust/crates/domains/accounting/src/facts/types/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own issuance of permissions, identity, legal advice, provider durability, financial recognition, transport delivery or cryptographic primitives. It uses the owning ports and reports observed results without recreating those authorities.

# Invariants

Expose typed fact variants; facts are scoped inputs, not posting commands.

Group qualification: Do not infer settlement, custody or a journal from a fact.

Reconciliation rule: typed fact catalogue preserves source identity and fact kind; equal amounts cannot collapse unlike fact types; direct owner interfaces are exactly sale.rs, purchase.rs, receipt.rs, payment.rs, transfer.rs, adjustment.rs, obligation.rs, noncash_event.rs. Merely importing the facade has no effects.

Exact direct planned child contracts: `adjustment.rs.md`, `noncash_event.rs.md`, `obligation.rs.md`, `payment.rs.md`, `purchase.rs.md`, `receipt.rs.md`, `sale.rs.md`, `transfer.rs.md`.

# Integration

```text
typed scoped document, payment or business observations
   ↓
rust/crates/domains/accounting/src/facts/types/mod.rs
   ↓
fact-to-intent resolver
```

Logical roles: Scope, SourceId, ExactAmount, Observations, EvidenceGrade. These are contract roles, not existing signatures or data types at this pin.

# Scalability

No semantic limit is imposed on eligible scoped `facts/types` records. Use named limits on input, fan-out or in-flight work and return actual observed coverage, not a silently truncated result.

# Determinism

Pin immutable versions, authorized selection, locale or rendering profile when applicable, and a stable key order. Replay from the same allowed inputs must preserve typed results and safely report changed authority.

# Resource safety

Use Safe Rust and bounded processing with explicit cancellation. Release scoped temporary buffers, cursors, staged resources and permits after every outcome. Do not treat disposal of transient work as confirmed rollback of any durable owner side effect.

# Errors

Distinguish unavailable required evidence, invalid or unsupported input, scope mismatch and incomplete coverage. For this module, a failed condition in its invariant prevents qualification; if an owner change is uncertain, reconcile the original operation rather than infer rollback.

# Serialization

Carry Scope, SourceId, ExactAmount, Observations, EvidenceGrade with schema version, scoped stable references and actual evidence grade. Use only authorized fields. Preserve missing, redacted or unsupported values separately from explicit zero/null.

# Testing

File-specific proposed acceptance (NotRun): A synthetic receipt fact and invoice fact each carry value 10; returned typed descriptors retain both kinds and original IDs.

Case trace: [ACCOUNTING-DESIGN.md](../../../ACCOUNTING-DESIGN.md) / ACC102-03.

[ACC102-03 acceptance](../../../ACCOUNTING-DESIGN.md) (NotRun). Cover this file’s exact invariant with qualifying and failing fixtures, checking typed result, scope/edition, and any actual owner outcome rather than a display status.

## As built, 2027-01-02

Built in `facts/types/mod.rs`. Tested by `an_unknown_kind_is_kept_by_its_name`.
