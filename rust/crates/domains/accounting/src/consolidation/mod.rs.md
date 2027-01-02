# Ownership

This file owns the `consolidation/mod` Accounting contract for the authorized group-report builder. Planned source: `rust/crates/domains/accounting/src/consolidation/mod.rs`, listed in the [pinned Accounting design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/accounting/ACCOUNTING-DESIGN.md). This source is not implemented at the pinned commit.

Exact planned placement: [pinned master](../../ACCOUNTING-DESIGN.md) at source line 1355; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own issuance of permissions, identity, legal advice, provider durability, financial recognition, transport delivery or cryptographic primitives. It uses the owning ports and reports observed results without recreating those authorities.

# Invariants

Own qualified group accounting treatment without modifying member Books.

Group qualification: A consolidated view cannot write member books.

Reconciliation rule: Consolidation view retains group cut, member population and measurement basis as independent qualifiers. Direct child contracts: `account_mapping.rs`, `changes_in_control.rs`, `consolidated_statements.rs`, `control_assessment.rs`, `equity_method.rs`, `foreign_operations.rs`, `noncontrolling_interests.rs`, `ownership_interests.rs`, `policy_alignment.rs`, `reporting_date_alignment.rs`, `reporting_group.rs`, `scope.rs`.

# Integration

```text
separately qualified member facts and group policy
   ↓
rust/crates/domains/accounting/src/consolidation/mod.rs
   ↓
authorized group-report builder
```

Logical roles: GroupEdition, MemberCut, CurrentControl, GroupAdjustment. These are contract roles, not existing signatures or data types at this pin.

# Scalability

No semantic limit is imposed on eligible scoped `consolidation` records. Use named limits on input, fan-out or in-flight work and return actual observed coverage, not a silently truncated result.

# Determinism

Pin immutable versions, authorized selection, locale or rendering profile when applicable, and a stable key order. Replay from the same allowed inputs must preserve typed results and safely report changed authority.

# Resource safety

Use Safe Rust and bounded processing with explicit cancellation. Release scoped temporary buffers, cursors, staged resources and permits after every outcome. Do not treat disposal of transient work as confirmed rollback of any durable owner side effect.

# Errors

Distinguish unavailable required evidence, invalid or unsupported input, scope mismatch and incomplete coverage. For this module, a failed condition in its invariant prevents qualification; if an owner change is uncertain, reconcile the original operation rather than infer rollback.

# Serialization

Carry GroupEdition, MemberCut, CurrentControl, GroupAdjustment with schema version, scoped stable references and actual evidence grade. Use only authorized fields. Preserve missing, redacted or unsupported values separately from explicit zero/null.

# Testing

Historical named case `ACC103-09` (NotRun), exact verified owner master line 2117; [owner master](../../ACCOUNTING-DESIGN.md).

File-specific proposed acceptance (NotRun): A group view requests member A and B but B unavailable; return A observation and incomplete group coverage.

[ACC103-09 acceptance](../../ACCOUNTING-DESIGN.md) (NotRun). Cover this file’s exact invariant with qualifying and failing fixtures, checking typed result, scope/edition, and any actual owner outcome rather than a display status.

## As built, 2027-01-02

Built in `consolidation.rs`. Tested by `group_adjustments_never_change_member_books`.
