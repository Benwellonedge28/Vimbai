# src/validation/engine.rs

## As built, 2027-01-01

The order checks run in: each line's shape first, then currencies, then each currency's balance, then places. A later check is not run on an entry an earlier one refused, and equal debits and credits never stand in for the others.

| Rule | Where it is tested |
| --- | --- |
| A bad line is reported before the totals are looked at | `a_bad_line_is_reported_before_the_totals_are_looked_at` in this file |

## The design

# Ownership

This file owns the Ledger Core `validation/engine` contract for qualified posting preparer. Its source destination, `rust/crates/kernel/ledger-core/src/validation/engine.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) and is not implemented at this commit.

Exact owning design pin: [rust/crates/kernel/ledger-core/LEDGER-DESIGN.md:515](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md#L515).

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Evaluate line structure before total balance; keep scope/currency and posting checks separate from pure arithmetic.

Legacy float results never supply exact posting qualification.

**File-specific invariant:** Pure validation representation separates line shape, exact currency and monetary-total invariants; equal debit/credit alone does not establish every predicate.

# Integration

```text
complete declared journal group and applicable policy evidence
   ↓
rust/crates/kernel/ledger-core/src/validation/engine.rs
   ↓
qualified posting preparer
```

Logical typed contract: ValidationRequest, ExactTotals, OrderedViolations, ActualCoverage. Reuse canonical owner types or adapters; these are contract roles, not declared Rust APIs at this pin.

# Scalability

No semantic limit is imposed on eligible scoped validation work. Use bounded deterministic validation and mark any unchecked mandatory predicate. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Use bounded deterministic validation and mark any unchecked mandatory predicate. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for InvalidLine, Unbalanced, IncompleteEvidence. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with ValidationRequest, ExactTotals, OrderedViolations, ActualCoverage. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

[LC98-02 acceptance](../../LEDGER-DESIGN.md) (NotRun). In this module, vary a low-order exact amount and provide a structurally invalid line in separate cases. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.

**File-specific proposed acceptance (NotRun):** Synthetic equal debit and credit values but one line has missing account-reference descriptor; report balanced arithmetic and incomplete structure independently without posting.

Original acceptance trace: `LC98-02`. This is design qualification only; execution and owner acceptance remain NotRun.
