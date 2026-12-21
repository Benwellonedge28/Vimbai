# monetary precision

**Proposed / NotRun.** [Named master path, line 3423](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/taxation/TAXATION-DESIGN.md#L3423); pinned Git blob 5bdce5413d029717917a7c29f3d563e775143573. [Reconciled owner design](../../TAXATION-DESIGN.md) and [implementation gates](../../../../../../review/BATCH-042-IMPLEMENTATION-GATES.md).

## Required behavior

Use Common exact denomination and documented rounding stage/context.

## Ownership and preservation

Tax decisions consume supplied approved policies; planning, filing evidence, settlement and posting are separate outcome classes. This is not a tax ruling or filing authorization. [Pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/taxation/TAXATION-DESIGN.md). Characterize existing admitted inputs/results before any replacement. Scope, exact semantics, version and owner evidence are required; no unqualified fallback. Unknown after a possible effect stays open and is resolved using the original identity, not a new commitment.

## Acceptance and stop condition

0.10 plus 0.20 is exact; unexplained denomination mismatch refuses addition.

Use synthetic scoped records and compare the responsible owner before/after independently of transport. Read-only operations must not dispatch a business write. Keep the new profile disabled until acceptance plus refusal/compatibility evidence pass for the exact candidate.


---

## Candidate 105: source-anchored implementation readiness

# Ownership

This file owns tax quantization and exact numeric basis.

# Does not own

This file does not own independent stock, settlement or ledger effects outside its declared authority.

# Invariants

Observed pinned source `rust/crates/domains/taxation/src/accounting.rs:337` (`pub fn list_returns<G: Graph + ?Sized>(`): Tax return read-side selects archived recorded returns and preserves their record representations in returned rows.

Revision 60 source observation at 2187ba166dcc (blob d61dc1be653231c4145067d6fcc84345d39cc73f): The pinned architecture names monetary-precision within Taxation.

Proposed qualified behavior: Record original Money, unit and approved conversion; apply named rounding stage and explicit residual, not a display-format shortcut.

Revision 48 source observation at 2187ba166dcc (blob d61dc1be653231c4145067d6fcc84345d39cc73f): Monetary precision is separately documented from regional policy.
Proposed protected behavior: Pin calculation and settlement scales, inclusivity and line/total rounding; keep traceable residual and do not silently lose cents.

Reconciliation rule: A historical return view preserves original recorded amount representation and calculation edition independently of display formatting; zero and absent remain distinct.

# Integration

```text
authorized tax and period evidence
   ↓
tax quantization and exact numeric basis
   ↓
qualified tax, compliance and accounting consumers
```

# Scalability

No semantic limit is imposed on eligible obligations, filings or exact amounts. Apply explicit bounded work budgets.

# Determinism

Freeze policy, source cut and exact ordering.

# Resource safety

Use bounded Safe Rust; never hold store locks during external I/O.

# Errors

Distinguish refused, incomplete, stale, unsupported and unknown effect.

# Serialization

Encode versioned rule, fact and edition identity, exact units and effective cut, and keep observed, calculated and posted states distinguishable.

Carry scoped original ID, committed source version, exact quantity/unit or decimal/currency, and separate typed evidence for each owner effect.

# Testing

File-specific proposed acceptance (NotRun): Synthetic two historical return rows have explicit zero versus missing amount; review preserves both original states and no inferred qualification.

Proposed acceptance IDs TFX07, TFX15 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs TC04 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]