# src/recovery_contracts/history_reconstruction.rs

## As built, 2027-01-01

Rebuilding a history in a place of its own, then checking it before anyone accepts it: every entry is there once, in order, linked and giving its commitment. The rebuild is accepted by a person, not by the check.

| Rule | Where it is tested |
| --- | --- |
| A rebuilt history that checks still waits for acceptance | `a_rebuilt_history_that_checks_still_waits_for_acceptance` in this file |

## The design

<!-- History Reconstruction owner evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the Ledger Core `recovery_contracts/history_reconstruction` contract for responsible activation owner. Its implementation or test destination, `rust/crates/kernel/ledger-core/src/recovery_contracts/history_reconstruction.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) and is not implemented at this commit. The pinned owner design declares `src/recovery_contracts/history_reconstruction.rs` at line 1483.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Rebuild in isolated staged state and validate exact identities, order, links and coverage before owner accepts. Verification is separate from restore execution and approval to activate.

# Integration

~~~text
actual isolated restore readback and approved recovery criteria
   ↓
History Reconstruction owner evidence
   ↓
responsible activation owner
~~~

# Scalability

No semantic limit is imposed on eligible scoped recovery contracts work. Retain prior active pointer on incompatible or incomplete staged comparisons. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Retain prior active pointer on incompatible or incomplete staged comparisons. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for MissingHistory, Divergence, DecisionAbsent. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with RecoveryId, SourceCut, TargetGeneration, EvidenceCoverage, OwnerDecision. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

**Proposed; NotRun.** Given: Staged restore retains counts and balances but one restored obligation has the wrong original account endpoint. Expected: Fail restore equivalence. Existing serving generation stays active; no local proof can authorize activation. At this module, retain separate scoped records from before and after an unavailable required observation; preserve the previously qualified value and make local coverage visibly incomplete.
