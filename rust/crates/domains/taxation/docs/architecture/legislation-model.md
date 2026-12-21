# legislation model

**Proposed / NotRun.** [Named master path, line 3420](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/taxation/TAXATION-DESIGN.md#L3420); pinned Git blob 5bdce5413d029717917a7c29f3d563e775143573. [Reconciled owner design](../../TAXATION-DESIGN.md) and [implementation gates](../../../../../../review/BATCH-042-IMPLEMENTATION-GATES.md).

## Required behavior

Retain approved instrument version, effective interval and separate recorded time.

## Ownership and preservation

Tax decisions consume supplied approved policies; planning, filing evidence, settlement and posting are separate outcome classes. This is not a tax ruling or filing authorization. [Pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/taxation/TAXATION-DESIGN.md). Characterize existing admitted inputs/results before any replacement. Scope, exact semantics, version and owner evidence are required; no unqualified fallback. Unknown after a possible effect stays open and is resolved using the original identity, not a new commitment.

## Acceptance and stop condition

Late correction leaves historic source and determinations queryable.

Use synthetic scoped records and compare the responsible owner before/after independently of transport. Read-only operations must not dispatch a business write. Keep the new profile disabled until acceptance plus refusal/compatibility evidence pass for the exact candidate.


## Reconciled owner-bound implementation handoff (NotRun)

Pinned owner-design narrative (not implementation evidence): [TAXATION-DESIGN.md](../../TAXATION-DESIGN.md) line 3420. Taxation names legislation-model as a dedicated owner architecture document.

Required invariant: Keep supplied legislation instrument edition, recorded time and externally approved effective interval distinct. A late source correction remains separate from the historic reviewed record; no legal or tax determination.

Proposed acceptance (NotRun): External source edition A was recorded at T1; edition B is received T2 and claims an earlier effective interval. Preserve both recorded times and reviewed historical edition.

### Prior proposed design requirements (not runtime evidence)

#### Ownership

This file owns immutable effective rule releases.

#### Does not own

This file does not own independent stock, settlement or ledger effects outside its declared authority.

#### Invariants

Revision 60 source observation at 2187ba166dcc (blob 1e273294c0e9a70f6a39b980b9c6f694ca50734f): The pinned architecture names legislation-model within Taxation.

Proposed qualified behavior: Keep historical enactment/commencement and approval knowledge time separate; activate only scoped signed evidence with reviewed applicability.

Revision 48 source observation at 2187ba166dcc (blob 1e273294c0e9a70f6a39b980b9c6f694ca50734f): Legislation modeling is documented apart from rate arithmetic.
Proposed protected behavior: Pin version, valid dates, source provenance and approval; retroactive release appends impact assessment without rewriting old return.

#### Integration

```text
authorized tax and period evidence
   ↓
immutable effective rule releases
   ↓
qualified tax, compliance and accounting consumers
```

#### Scalability

No semantic limit is imposed on eligible obligations, filings or exact amounts. Apply explicit bounded work budgets.

#### Determinism

Freeze policy, source cut and exact ordering.

#### Resource safety

Use bounded Safe Rust; never hold store locks during external I/O.

#### Errors

Distinguish refused, incomplete, stale, unsupported and unknown effect.

#### Serialization

Encode versioned rule, fact and edition identity, exact units and effective cut, and keep observed, calculated and posted states distinguishable.

Carry scoped original ID, committed source version, exact quantity/unit or decimal/currency, and separate typed evidence for each owner effect.

#### Testing

Proposed acceptance IDs TFX01, TFX14 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs TC02, TC07 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---
