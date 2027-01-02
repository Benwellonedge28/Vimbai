# src/journal/compound.rs

## As built, 2027-01-01

An entry with many lines on each side. It is accepted when every currency balances on its own; the number of lines on each side does not matter.

| Rule | Where it is tested |
| --- | --- |
| Three debits against two credits balance when the sums agree | `three_debits_against_two_credits_balance_when_the_sums_agree` in this file |

## The design

<!-- Ledger Core compound; planned design only, no implementation claimed. -->

# Ownership

This file owns the Ledger Core `journal/compound` contract for posting intent or readback verifier. Its source destination, `rust/crates/kernel/ledger-core/src/journal/compound.rs`, is planned in the pinned crate design and is not implemented at this commit.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Accept multiple declared debit/credit lines while requiring balanced groups under the declared multi-currency policy. Exact immutable lines and complete membership remain associated across original and correction editions.

# Integration

~~~text
scope-bound journal and owner-visible source editions
   ↓
Ledger Core compound
   ↓
posting intent or readback verifier
~~~

# Scalability

No semantic limit is imposed on eligible scoped journal work. Check canonical membership in stable order with bounded state and refuse incomplete authoritative output. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Check canonical membership in stable order with bounded state and refuse incomplete authoritative output. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for MissingLine, WrongScope, InvalidLink. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with JournalId, LineId, Scope, EffectKind, RecordedCut. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

**Proposed; NotRun.** LC98-03 acceptance (NotRun). In this module, remove one required line or change reversal multiplicity while holding group totals constant. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes. Named owner fixture LC98-03: Given: An original has two identical USD 25 debit lines for A and one USD 50 credit line for B. Proposed reversal uses one USD 50 credit in A instead of two USD 25 credits. Expected: Reject the line-multiplicity mismatch despite matching aggregate effects; leave original immutable.
