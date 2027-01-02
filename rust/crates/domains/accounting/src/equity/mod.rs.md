# Ownership

This file owns the `equity/mod` Accounting contract for the equity statement builder. Planned source: `rust/crates/domains/accounting/src/equity/mod.rs`, listed in the [pinned Accounting design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/accounting/ACCOUNTING-DESIGN.md). This source is not implemented at the pinned commit.

Exact planned placement: [pinned master](../../ACCOUNTING-DESIGN.md) at source line 1295; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own issuance of permissions, identity, legal advice, provider durability, financial recognition, transport delivery or cryptographic primitives. It uses the owning ports and reports observed results without recreating those authorities.

# Invariants

Own Equity accounting treatment, not legal share registry, custody or distribution execution.

Group qualification: Declaration, verified payment and posting remain separate.

Reconciliation rule: Equity read facade retains ownership records and observed accounting effects as separate reference families. Direct child contracts: `capital_accounts.rs`, `changes_in_equity.rs`, `distributions.rs`, `dividends.rs`, `drawings.rs`, `ownership_contributions.rs`, `reserves.rs`, `retained_earnings.rs`.

# Integration

```text
Ownership facts and independent verified settlement
   ↓
rust/crates/domains/accounting/src/equity/mod.rs
   ↓
equity statement builder
```

Logical roles: OwnerScope, Declaration, EquityComponent, DurableEffect. These are contract roles, not existing signatures or data types at this pin.

# Scalability

No semantic limit is imposed on eligible scoped `equity` records. Use named limits on input, fan-out or in-flight work and return actual observed coverage, not a silently truncated result.

# Determinism

Pin immutable versions, authorized selection, locale or rendering profile when applicable, and a stable key order. Replay from the same allowed inputs must preserve typed results and safely report changed authority.

# Resource safety

Use Safe Rust and bounded processing with explicit cancellation. Release scoped temporary buffers, cursors, staged resources and permits after every outcome. Do not treat disposal of transient work as confirmed rollback of any durable owner side effect.

# Errors

Distinguish unavailable required evidence, invalid or unsupported input, scope mismatch and incomplete coverage. For this module, a failed condition in its invariant prevents qualification; if an owner change is uncertain, reconcile the original operation rather than infer rollback.

# Serialization

Carry OwnerScope, Declaration, EquityComponent, DurableEffect with schema version, scoped stable references and actual evidence grade. Use only authorized fields. Preserve missing, redacted or unsupported values separately from explicit zero/null.

# Testing

Historical named case `ACC103-08` (NotRun), exact verified owner master line 2115; [owner master](../../ACCOUNTING-DESIGN.md).

File-specific proposed acceptance (NotRun): A share-register descriptor exists but no accounting receipt; report register observation and accounting outcome unknown.

[ACC103-08 acceptance](../../ACCOUNTING-DESIGN.md) (NotRun). Cover this file’s exact invariant with qualifying and failing fixtures, checking typed result, scope/edition, and any actual owner outcome rather than a display status.

## As built, 2027-01-02

Built in `equity.rs`. Tested by `a_notice_alone_is_not_verified`.
