# tests/foundation.rs

## As built, 2027-01-01

The foundation across the crate's public face: one operation id in two Books is two operations, results of two Books never mix, and an unknown version is refused.

| Rule | Where it is tested |
| --- | --- |
| The same operation id in two books posts in each and neither sees the other | `the_same_operation_id_in_two_books_posts_in_each_and_neither_sees_the_other` in this file |
| An entry sent to another books door is refused | `an_entry_sent_to_another_books_door_is_refused` in this file |
| Unknown versions are refused at the public face | `unknown_versions_are_refused_at_the_public_face` in this file |

## The design

# Ownership

This file owns the Ledger Core `tests/foundation` contract for implementation acceptance runner. Its implementation or test destination, `rust/crates/kernel/ledger-core/tests/foundation.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) and is not implemented at this commit.

Exact planned placement: [pinned master](../LEDGER-DESIGN.md) at source line 1794; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Cover same printable operation ID in two Books, distinct result namespaces, unknown version refusal and no cross-scope leakage.

No test merits Pass unless it exercises the stated effect and its failure boundary under a declared backend or pure fixture.

Reconciliation rule: Fixture preserves independent typed identity and schema qualifiers even where display text overlaps.

# Integration

```text
deterministic feature fixtures and adapter readback harness
   ↓
rust/crates/kernel/ledger-core/tests/foundation.rs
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

File-specific proposed acceptance (NotRun): Two synthetic references use caption X under distinct kind and schema-version tags; round-trip yields separate qualified identities.

[LC99-13 acceptance](../LEDGER-DESIGN.md) (NotRun). In this module, run the listed positive/negative invariant and compare actual coverage and durable effects with the declared oracle. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.
