# Ownership

This file owns the `fund_accounting/grants/mod` Accounting contract for the grant recognition decision. Planned source: `rust/crates/domains/accounting/src/fund_accounting/grants/mod.rs`, listed in the [pinned Accounting design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/accounting/ACCOUNTING-DESIGN.md). This source is not implemented at the pinned commit.

Exact repository placement verified against [pinned master](../../../ACCOUNTING-DESIGN.md) line 1326 for `rust/crates/domains/accounting/src/fund_accounting/grants/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own issuance of permissions, identity, legal advice, provider durability, financial recognition, transport delivery or cryptographic primitives. It uses the owning ports and reports observed results without recreating those authorities.

# Invariants

Expose grant accounting from independently observed conditions, restrictions and receipts.

Group qualification: Grant pledge and received amount cannot establish released revenue.

Reconciliation rule: grant accounting catalogue separates source grant record and restricted-fund designation, not receipt or posting evidence; direct owner interfaces are exactly recognition.rs, conditions.rs, deferred_grants.rs, releases.rs. Merely importing the facade has no effects.

Exact direct planned child contracts: `conditions.rs.md`, `deferred_grants.rs.md`, `recognition.rs.md`, `releases.rs.md`.

# Integration

```text
grant identity and separately observed conditions
   ↓
rust/crates/domains/accounting/src/fund_accounting/grants/mod.rs
   ↓
grant recognition decision
```

Logical roles: GrantId, ConditionScope, VerifiedReceipt, Release. These are contract roles, not existing signatures or data types at this pin.

# Scalability

No semantic limit is imposed on eligible scoped `fund_accounting/grants` records. Use named limits on input, fan-out or in-flight work and return actual observed coverage, not a silently truncated result.

# Determinism

Pin immutable versions, authorized selection, locale or rendering profile when applicable, and a stable key order. Replay from the same allowed inputs must preserve typed results and safely report changed authority.

# Resource safety

Use Safe Rust and bounded processing with explicit cancellation. Release scoped temporary buffers, cursors, staged resources and permits after every outcome. Do not treat disposal of transient work as confirmed rollback of any durable owner side effect.

# Errors

Distinguish unavailable required evidence, invalid or unsupported input, scope mismatch and incomplete coverage. For this module, a failed condition in its invariant prevents qualification; if an owner change is uncertain, reconcile the original operation rather than infer rollback.

# Serialization

Carry GrantId, ConditionScope, VerifiedReceipt, Release with schema version, scoped stable references and actual evidence grade. Use only authorized fields. Preserve missing, redacted or unsupported values separately from explicit zero/null.

# Testing

File-specific proposed acceptance (NotRun): A fictional pledged grant and received grant share value but different source identifiers; show separate statuses without recording journal.

Case trace: [ACCOUNTING-DESIGN.md](../../../ACCOUNTING-DESIGN.md) / ACC103-07.

[ACC103-07 acceptance](../../../ACCOUNTING-DESIGN.md) (NotRun). Cover this file’s exact invariant with qualifying and failing fixtures, checking typed result, scope/edition, and any actual owner outcome rather than a display status.

## As built, 2027-01-02

Built in `fund_accounting/grants.rs`.
