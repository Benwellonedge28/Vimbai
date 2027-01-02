<!-- Accounting income expenses contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the `consolidation/eliminations/income_expenses` Accounting contract for the group-only adjustment reader. Planned source: `rust/crates/domains/accounting/src/consolidation/eliminations/income_expenses.rs`, listed in the pinned Accounting design. This source is not implemented at the pinned commit.

# Does not own

This file does not own issuance of permissions, identity, legal advice, provider durability, financial recognition, transport delivery or cryptographic primitives. It uses the owning ports and reports observed results without recreating those authorities; no external dispatch, physical control, or financial effect.

# Invariants

Pair exact independently recognized intra-group income and expense by currency, basis and effective cut. Group qualification: Correcting group view never mutates a member's journal.

# Integration

~~~text
compatible independently verified member effects
   ↓
Accounting income expenses contract
   ↓
group-only adjustment reader
~~~

# Scalability

No semantic limit is imposed on eligible scoped `consolidation/eliminations` records. Use named limits on input, fan-out or in-flight work and return actual observed coverage, not a silently truncated result.

# Determinism

Pin immutable versions, authorized selection, locale or rendering profile when applicable, and a stable key order. Replay from the same allowed inputs must preserve typed results and safely report changed authority.

# Resource safety

Use Safe Rust and bounded processing with explicit cancellation. Release scoped temporary buffers, cursors, staged resources and permits after every outcome. Do not treat disposal of transient work as confirmed rollback of any durable owner side effect.

# Errors

Distinguish unavailable required evidence, invalid or unsupported input, scope mismatch and incomplete coverage. For this module, a failed condition in its invariant prevents qualification; if an owner change is uncertain, reconcile the original operation rather than infer rollback.

# Serialization

Carry BatchCut, MemberEffectPair, ExactDelta, Coverage with schema version, scoped stable references and actual evidence grade. Use only authorized fields. Preserve missing, redacted or unsupported values separately from explicit zero/null.

# Testing

**Proposed; NotRun.** ACC103-09 (NotRun). Given: Two member Books carry equal numbers in different currencies; the group view has valid authorization on only one side. Expected: Keep incomparable or limited match, do not reveal restricted entity IDs, and do not adjust either member's independent ledger. Separate synthetic fixture: USD120 member income and USD120 member expense share counterpart IDs but period P1 versus P2; do not pair on amount before matching compatible effective cut.

## As built, 2027-01-02

Built in `consolidation/eliminations/income_expenses.rs`. Tested by `income_and_expense_pair_exactly`.
