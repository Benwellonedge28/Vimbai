# tests/double_entry.rs

## As built, 2027-01-01

Double entry across the public face: the order of lines does not change whether an entry balances, a line on both sides is refused, and a short credit is refused.

| Rule | Where it is tested |
| --- | --- |
| Line order does not change the answer | `line_order_does_not_change_the_answer` in this file |
| A line on both sides and a short credit are refused | `a_line_on_both_sides_and_a_short_credit_are_refused` in this file |
| Generated identities repeat for a seed | `generated_identities_repeat_for_a_seed` in this file |

## The design

# Ownership

This file owns the Ledger Core `tests/double_entry` contract for implementation acceptance runner. Its implementation or test destination, `rust/crates/kernel/ledger-core/tests/double_entry.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) and is not implemented at this commit.

Exact planned placement: [pinned master](../LEDGER-DESIGN.md) at source line 1796; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Permute valid line ordering, introduce a both-sided line, and require exact totals only for a fully valid selection.

No test merits Pass unless it exercises the stated effect and its failure boundary under a declared backend or pure fixture.

Reconciliation rule: Read-only exact arithmetic fixture preserves actual constituent identities alongside independent totals and line-observation coverage.

# Integration

```text
deterministic feature fixtures and adapter readback harness
   ↓
rust/crates/kernel/ledger-core/tests/double_entry.rs
   ↓
implementation acceptance runner
```

Logical typed contract: FixtureId, ExactInput, ExpectedResult, ObservedResult, BackendGrade. Reuse canonical owner types or adapters; these are contract roles, not declared Rust APIs at this pin.

# Scalability

No semantic limit is imposed on eligible scoped tests work. Keep fixture/resource use explicit and fully isolated; skip claims for tests that could not run. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Keep fixture/resource use explicit and fully isolated; skip claims for tests that could not run. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for AssertionFailed, FixtureInvalid, BackendUnavailable. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with FixtureId, ExactInput, ExpectedResult, ObservedResult, BackendGrade. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

Historical named case `LC99-13` (NotRun), exact verified owner master line 2517; [owner master](../LEDGER-DESIGN.md).

File-specific proposed acceptance (NotRun): Synthetic lines A and B each 10 in opposite directions produce equal visible totals; removing an expected zero line C leaves visible amounts equal but membership incomplete.

[LC99-13 acceptance](../LEDGER-DESIGN.md) (NotRun). In this module, run the listed positive/negative invariant and compare actual coverage and durable effects with the declared oracle. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.
