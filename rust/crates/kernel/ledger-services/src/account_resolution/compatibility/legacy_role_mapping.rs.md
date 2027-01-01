<!-- Ledger Services legacy role mapping; planned design only, no implementation claimed. -->

# Ownership

This file owns the Ledger Services `account_resolution/compatibility/legacy_role_mapping` contract for authorized journal preparer. Its source destination, `rust/crates/kernel/ledger-services/src/account_resolution/compatibility/legacy_role_mapping.rs`, is planned in the pinned crate design and is not implemented at this commit.

# Does not own

This file does not own chart policy, domain accounting treatment, authorization decisions, exact numeric primitives, canonical ledger effects, or database isolation. Read those from their owning services; this module composes them for its declared result.

# Invariants

Backfill proposed roles only after confirming stable identity and scope; preserve old roleless accounts until owner review. Resolve under the pinned chart, expected type and operation; only qualified candidates may proceed to owner validation.

# Integration

~~~text
versioned chart and approved role or explicit account selector
   ↓
Ledger Services legacy role mapping
   ↓
authorized journal preparer
~~~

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

**Proposed; NotRun.** LS96-01 acceptance (NotRun). In this module, present a complete unique mapping, then introduce wrong account kind or another eligible candidate while preserving the legacy answer. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes. Named owner fixture LS96-01: Given: Two active revenue accounts use the same role. A legacy consumer still receives a first match, while a protected request also supplies an explicit liability account number for a revenue posting. Expected: Protected role lookup returns Ambiguous; explicit selection returns wrong kind and does not fall back. No posting proceeds. Legacy responses stay readable.

## As built, 2027-01-01

Built in `legacy_role_mapping.rs`. Tested by `one_fit_is_proposed_and_two_are_left_for_a_person`. The ledger kernel's own types are reused rather than made again.
