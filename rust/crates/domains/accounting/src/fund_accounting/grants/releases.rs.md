<!-- Fund Accounting Grants Releases evidence cut; planned design only, no implementation claimed. -->

# Ownership

This file owns the `fund_accounting/grants/releases` Accounting contract for the grant recognition decision. Planned source: `rust/crates/domains/accounting/src/fund_accounting/grants/releases.rs`, listed in the [pinned Accounting design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/accounting/ACCOUNTING-DESIGN.md). This source is not implemented at the pinned commit. The pinned owner design declares `src/fund_accounting/grants/releases.rs` at line 1330.

# Does not own

This file does not own issuance of permissions, identity, legal advice, provider durability, financial recognition, transport delivery or cryptographic primitives. It uses the owning ports and reports observed results without recreating those authorities.

# Invariants

Recognize only the eligible portion and preserve unapplied restricted remainder by original grant ID. Group qualification: Grant pledge and received amount cannot establish released revenue.

# Integration

~~~text
grant identity and separately observed conditions
   ↓
Fund Accounting Grants Releases evidence cut
   ↓
grant recognition decision
~~~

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

**Proposed; NotRun.** Qualified release 100 for R1 does not qualify a pending 100 for R2, even with the same caption.

## As built, 2027-01-02

Built in `fund_accounting/grants/releases.rs`. Tested by `the_remainder_keeps_its_grant_id`.
