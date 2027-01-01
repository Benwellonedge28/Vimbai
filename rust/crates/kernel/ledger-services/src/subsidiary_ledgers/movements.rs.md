<!-- Ledger Services movements; planned design only, no implementation claimed. -->

# Ownership

This file owns the Ledger Services `subsidiary_ledgers/movements` contract for scoped subledger or reconciliation reader. Its source destination, `rust/crates/kernel/ledger-services/src/subsidiary_ledgers/movements.rs`, is planned in the pinned crate design and is not implemented at this commit.

# Does not own

This file does not own chart policy, domain accounting treatment, authorization decisions, exact numeric primitives, canonical ledger effects, or database isolation. Read those from their owning services; this module composes them for its declared result.

# Invariants

Order by versioned stable source/effect keys; deduplicate repeated deliveries without losing corrective movements. Require compatible cuts, recorded mapping and independent coverage on each side.

# Integration

~~~text
subsidiary owner records and canonical control evidence
   ↓
Ledger Services movements
   ↓
scoped subledger or reconciliation reader
~~~

# Scalability

No semantic limit is imposed on eligible scoped subsidiary ledgers work. Read partitions by stable relationship IDs and preserve missing/withheld partitions. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Read partitions by stable relationship IDs and preserve missing/withheld partitions. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for UnknownOpening, IncomparableCut, MappingMismatch. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with SubledgerRef, ScopedMapping, ControlCut, SubsidiaryCut, ExactAmounts. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

**Proposed; NotRun.** LS96-04 acceptance (NotRun). In this module, use a complete relationship, then substitute an equal-valued different subsidiary or withhold one required partition. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes. Named owner fixture LS96-04: Given: Control and subsidiary totals both show USD 120.00, but one expected subsidiary was replaced by a different equal-valued identity and one opening balance is missing. Expected: No qualified reconciliation; preserve mapping mismatch and absent opening separately. A missing input cannot be rendered as zero.

## As built, 2027-01-01

Built in `movements.rs`. Tested by `a_repeated_delivery_is_kept_once_and_a_correction_is_kept`. The ledger kernel's own types are reused rather than made again.
