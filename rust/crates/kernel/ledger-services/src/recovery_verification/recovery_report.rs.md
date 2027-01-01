<!-- Recovery Report; planned design only, no implementation claimed. -->

# Ownership

This file owns the Ledger Services `recovery_verification/recovery_report` contract for authorized recovery owner. The pinned owner design declares `src/recovery_verification/recovery_report.rs` at line 974.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Separate decoded, restored, verified and activation authorized; include failed and unexecuted criteria. A verified restore is distinct from granted activation; never repair production as part of verification.

# Integration

~~~text
staged restore and independently read source
   ↓
Recovery Report
   ↓
authorized recovery owner
~~~

# Scalability

No semantic limit is imposed on eligible scoped recovery verification work. Compare scoped ranges incrementally and preserve the previous active generation on error. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Compare scoped ranges incrementally and preserve the previous active generation on error. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for MissingRecord, Divergence, UnapprovedActivation. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with RecoveryId, SourceCut, StagedGeneration, Mapping, ActivationEvidence. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

**Proposed; NotRun.** Given: A staging restore has the same counts and USD 500 total but an obligation links to a different supplier ID. The reply for an earlier write was also lost. Expected: Block activation for endpoint divergence. Resolve uncertainty of the earlier write independently with its original operation ID, never repost. In this module, restore equal counts with a changed endpoint, then retry an interrupted operation under the original ID. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.

## As built, 2027-01-01

Built in `recovery_report.rs`. Tested by `a_copy_missing_one_entry_and_changing_another_is_not_ready`. The ledger kernel's own types are reused rather than made again.
