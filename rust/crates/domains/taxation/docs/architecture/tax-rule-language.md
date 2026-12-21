# tax rule language

**Proposed / NotRun.** [Named master path, line 3421](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/taxation/TAXATION-DESIGN.md#L3421); pinned Git blob 5bdce5413d029717917a7c29f3d563e775143573. [Reconciled owner design](../../TAXATION-DESIGN.md) and [implementation gates](../../../../../../review/BATCH-042-IMPLEMENTATION-GATES.md).

## Required behavior

Use inert typed, versioned terms, explicit priority and bounded qualified operations.

## Ownership and preservation

Tax decisions consume supplied approved policies; planning, filing evidence, settlement and posting are separate outcome classes. This is not a tax ruling or filing authorization. [Pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/taxation/TAXATION-DESIGN.md). Characterize existing admitted inputs/results before any replacement. Scope, exact semantics, version and owner evidence are required; no unqualified fallback. Unknown after a possible effect stays open and is resolved using the original identity, not a new commitment.

## Acceptance and stop condition

Unapproved operation cannot activate or partly evaluate a rule.

Use synthetic scoped records and compare the responsible owner before/after independently of transport. Read-only operations must not dispatch a business write. Keep the new profile disabled until acceptance plus refusal/compatibility evidence pass for the exact candidate.


## Reconciled owner-bound implementation handoff (NotRun)

Pinned owner-design narrative (not implementation evidence): [TAXATION-DESIGN.md](../../TAXATION-DESIGN.md) line 3421. Taxation has a separate rule-language architecture document.

Required invariant: Record opaque external rule description schema and edition, reviewed provenance and dependency references. An unknown or unsupported descriptor remains uninterpreted; no arbitrary code, tax advice, partial owner effect or activation.

Proposed acceptance (NotRun): Two externally reviewed synthetic descriptors share a title but have different schema editions. Retain both; unsupported edition produces unresolved status without changing any reviewed record.

### Prior proposed design requirements (not runtime evidence)

#### Ownership

This file owns rule expression and deterministic evaluation.

#### Does not own

This file does not own independent stock, settlement or ledger effects outside its declared authority.

#### Invariants

Revision 60 source observation at 2187ba166dcc (blob 9ba6523cce39660bddaa6cccbd5667a29d0c6553): The pinned architecture names tax-rule-language within Taxation.

Proposed qualified behavior: Validate versioned schema, dependencies and authority; no external code invocation or effect during evaluation.

Revision 48 source observation at 2187ba166dcc (blob 9ba6523cce39660bddaa6cccbd5667a29d0c6553): Tax rules have a dedicated architecture document.
Proposed protected behavior: Version supported operators and measure types, type-check before activation, and reject invalid inputs rather than treat as zero.

#### Integration

```text
authorized tax and period evidence
   ↓
rule expression and deterministic evaluation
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

Proposed acceptance IDs TFX02, TFX14 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs TC01, TC04 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---
