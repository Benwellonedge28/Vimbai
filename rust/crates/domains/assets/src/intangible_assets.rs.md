# intangible_assets.rs design contract

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Intangible assets and what is written off them each month. The rules of the calculation are tested in the file.

| Rule | Where it is tested |
| --- | --- |
| Amounts are read and changed in the money the Book keeps now | No test of its own yet; tested in `rust/crates/platform/books/src/configuration/figures.rs` |

**Contract:** TRUST8-043 · **Owner lane:** Assets · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/assets/src/intangible_assets.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Classify admitted asset eligibility and track evidence, dates and rights without treating expenditure as automatically capitalized.

## Boundary and compatibility

Assets owns the scoped asset register and lifecycle observations; Accounting owns interpretation, and Ledger authority confirms postings. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

IntangibleRecognitionNotQualified prevents authoritative amount. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-043-A1

Unapproved source expense cannot be reclassified by registering similarly named asset. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 114 readiness rider: Keep amortized rights and termination separate

[Review scope](../../../../../review/BATCH-114-PURCHASE-PAYABLES-PACKET.md). Existing design and scoped repository observations reconciled in this purchase and payables packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `111fbb15180272cc7a8b0aa7becdef0d70cacfb8`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Assets rights register

**Typed input and preconditions:** RightsAssetId, named acquisition evidence, amortization cut and termination receipt; pinned tracks exact residual and active-only amortization..

**Required result:** Keep retained purchase/renewal history and distinguish completed measurement from expired rights.

**Failure/no-effect boundary:** Fully amortized or residual value cannot prove termination or remove evidence.

**Acceptance cases (NotRun):**

- B114-22-A: Rights with zero book residual retain original contract reference.
- B114-22-B: Termination needs independent evidence even after last schedule release.


## Reconciled implementation contract: Recover saved intangible revision and missing entry

### Ownership

This file owns Recover saved intangible revision and missing entry as an exact, scoped administrative record.

### Does not own

This file does not own Ledger posting, external actions, ownership change or live authority.

### Invariants

Pinned compatibility path updates asset balances before creating the amortization entry. A qualified read must preserve the old amount/history and reconcile the original asset revision and period before reporting a charge; never infer posting.

### Integration

~~~text
Assets owner evidence
   ↓
Recover saved intangible revision and missing entry
   ↓
Recover saved intangible revision and missing entry consumer with a pinned Book scope
~~~

### Scalability

Admit bounded source rows and exact-unit work before processing; keep explicit incomplete coverage

### Determinism

Pin scope, policy version and source ordering; original source IDs survive replay

### Resource safety

Use checked arithmetic and cancellation without partial qualified publication

### Errors

Missing or mismatched evidence yields a typed unresolved state without downstream business effects

### Serialization

Version amount, currency, unit, snapshot and provenance separately from compatibility presentation

### Testing

**Proposed; NotRun.** A fictional USD10 charge updates the asset but the entry fails. A later read describes PendingEntry with the original operation; replay must not advance the balance a second time. No Ledger Services receipt means not posted.


## Canonical flat-root reconciliation (NotRun)

Pinned owner design: [ASSETS-DESIGN.md](../ASSETS-DESIGN.md) line 450.

The current flat module remains canonical. Keep software, patent and other category descriptors separate from the underlying right evidence and never infer legal or financial recognition from a category tag.

Complete direct planned children (documentation only): `recognition.rs`, `identifiable_rights.rs`, `software.rs`, `patents.rs`, `licences.rs`, `copyrights.rs`, `research.rs`, `development.rs`, `useful_life.rs`, `derecognition.rs`. No nested Rust root is added.

Proposed acceptance (NotRun): Create two inert descriptors Intangible-A class software and Intangible-B class patent with the same display label Demo; omit right-evidence references. Expect two separate IDs and class descriptors while underlying rights and recognition remain unconfirmed.

### Original planned module requirements (future, NotRun)

#### Ownership

This file owns the intangible assets module surface contract for Assets `intangible_assets`. The planned target `src/intangible_assets/mod.rs` appears in the [pinned master](../ASSETS-DESIGN.md) at source line 450.

#### Does not own

This file does not own Inventory movements, biological processes, equipment control, payment execution, Accounting recognition or ledger posting.

#### Invariants

Class, physical custody, economic ownership and recording scope are distinct. Use stable IDs and sourced classification; a reference or possession alone does not establish title. Expose the mapped local interfaces: `copyrights.rs`, `derecognition.rs`, `development.rs`, `identifiable_rights.rs`, `licences.rs`, `patents.rs`, `recognition.rs`, `research.rs`, `software.rs`, `useful_life.rs`. Importing the module commits nothing and changes no authority. Keep the [existing flat module](intangible_assets.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

#### Integration

```text
authorized asset purchase or ownership evidence
   ↓
intangible assets module surface
   ↓
asset register and measurement intake
```

Preserve original scoped source and exact evidence; proposed, registered, measured, recognized, settled, and independently posted are distinct.

#### Scalability

No semantic limit is imposed on eligible intangible assets module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

#### Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

#### Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

#### Errors

Return `OwnershipUnverified`, `ClassUnsupported`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

#### Serialization

Version `asset_id`, `component_id`, `ownership_ref`, `class_edition`, `use_start`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

#### Testing

Apply [A01](../ASSETS-ACCEPTANCE-171.md#a01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
