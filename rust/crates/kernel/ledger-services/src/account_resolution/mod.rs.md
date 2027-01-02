# Ownership

This file owns the Ledger Services `account_resolution/mod` contract for authorized journal preparer. Its source destination, `rust/crates/kernel/ledger-services/src/account_resolution/mod.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md) and is not implemented at this commit.

Exact planned placement: [pinned master](../../LEDGER-SERVICES-DESIGN.md) at source line 235; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own chart policy, domain accounting treatment, authorization decisions, exact numeric primitives, canonical ledger effects, or database isolation. Read those from their owning services; this module composes them for its declared result.

# Invariants

Publish resolution and evidence interfaces while keeping legacy lookup behind an explicit compatibility path.

Resolve under the pinned chart, expected type and operation; only qualified candidates may proceed to owner validation.

Reconciliation rule: Read facade retains distinct explicit-reference and candidate lookup descriptors without implying an accepted account selection. Direct child contracts: `ambiguity.rs`, `batch_resolution.rs`, `candidates.rs`, `eligibility.rs`, `historical_resolution.rs`, `inactive_account.rs`, `missing_account.rs`, `purpose.rs`, `purpose_reference.rs`, `request.rs`, `resolution_evidence.rs`, `resolution_policy.rs`, `resolver.rs`, `result.rs`, `role_reference.rs`.

# Integration

```text
versioned chart and approved role or explicit account selector
   ↓
rust/crates/kernel/ledger-services/src/account_resolution/mod.rs
   ↓
authorized journal preparer
```

Logical typed contract: ChartCut, Selector, ExpectedKind, CandidateSet, DecisionEvidence. Reuse canonical owner types or adapters; these are contract roles, not declared Rust APIs at this pin.

# Scalability

No semantic limit is imposed on eligible scoped account resolution work. Stop when deterministic ambiguity is proven, but require complete relevant coverage before claiming uniqueness. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Stop when deterministic ambiguity is proven, but require complete relevant coverage before claiming uniqueness. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for UnknownAccount, InactiveAccount, AmbiguousRole, IncompleteChart. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with ChartCut, Selector, ExpectedKind, CandidateSet, DecisionEvidence. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

Historical named case `LS96-01` (NotRun), exact verified owner master line 12348; [owner master](../../LEDGER-SERVICES-DESIGN.md).

File-specific proposed acceptance (NotRun): A fixture lookup returns two possible reference candidates A and B; response keeps both stable IDs and ambiguity.

[LS96-01 acceptance](../../LEDGER-SERVICES-DESIGN.md) (NotRun). In this module, present a complete unique mapping, then introduce wrong account kind or another eligible candidate while preserving the legacy answer. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.

## As built, 2027-01-01

Built in `mod.rs`. Tested by `two_candidates_are_both_kept_as_an_ambiguity`. The ledger kernel's own types are reused rather than made again.
