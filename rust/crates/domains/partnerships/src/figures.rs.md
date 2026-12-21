# figures.rs design contract

**Contract:** TRUST9-066 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/partnerships/src/figures.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Compute exact scoped partner shares under admitted ratios and common currency; reconcile residues explicitly.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

PartnerValuationMissing blocks unqualified aggregate. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-066-A1

Three allocable units shared equally yield three total. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled implementation contract: Keep capital arithmetic separate from contributed cash

### Ownership

This file owns read-only exact capital-sum compatibility and independent payment-status provenance.

### Does not own

This file does not own partner rights, classification decisions, account transfers, payout or Ledger posting.

### Invariants

Pinned total_capital folds partner_contribution over supplied rows using Common Money; a missing contribution is accepted as compatibility zero. Show confirmed amounts only when record identity, scope and source receipt qualify; avoid casting a commitment, a partner loan, or a legacy missing field as independently received capital.

### Integration

~~~text
Scoped partner rows, contribution receipts and exact basis owner evidence
   ↓
Keep capital arithmetic separate from contributed cash
   ↓
Authorized capital summary reviewer
~~~

### Scalability

Use incremental bounded sums with source row completeness; no silent truncation.

### Determinism

Preserve row identity and exact denomination; valuation cut and confirmed receipt status are separate.

### Resource safety

Allow only scoped rows and avoid showing amounts from unrelated partners or Books.

### Errors

MissingQualifiedReceipt does not change legacy result or imply actual payment.

### Serialization

Versioned PartnerId, ContributionRef, exact Money, source cut and planned/confirmed classification.

### Testing

**Proposed; NotRun.** Original profile GCX08: a computed departing-partner amount is not cash settlement. Rev176 P02: report USD100 committed, USD60 verified and USD40 outstanding; a separate USD20 loan and legacy absent zero must not change verified capital.


## Reconciled future split — documentation only (NotRun)

The pinned active flat source `rust/crates/domains/partnerships/src/figures.rs` remains the sole current module. A nested `mod.rs` is a future plan only; no parallel module or source relocation is authorized. Preserve existing exports and all predecessor bytes.

Exact owning plan: [rust/crates/domains/partnerships/PARTNERSHIPS-DESIGN.md:1822](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/partnerships/PARTNERSHIPS-DESIGN.md#L1822).

Inert owner-local facade preserves supplied calculation basis, original source period/reference and residual/evidence descriptors independent of actual allocation. Import changes no financial or authority state. Exact direct Rust planned child contracts: contribution_total.rs, commitment_total.rs, entitlement_total.rs, ratio_validation.rs, proportional_allocation.rs, residual_allocation.rs, sacrificing_ratio.rs, gaining_ratio.rs, time_weighted_allocation.rs, capital_deficiency.rs, settlement_total.rs, group_pool_binding.rs, reconciliation.rs.

Exact direct child contracts: `rust/crates/domains/partnerships/src/figures/capital_deficiency.rs.md`, `rust/crates/domains/partnerships/src/figures/commitment_total.rs.md`, `rust/crates/domains/partnerships/src/figures/contribution_total.rs.md`, `rust/crates/domains/partnerships/src/figures/entitlement_total.rs.md`, `rust/crates/domains/partnerships/src/figures/gaining_ratio.rs.md`, `rust/crates/domains/partnerships/src/figures/group_pool_binding.rs.md`, `rust/crates/domains/partnerships/src/figures/proportional_allocation.rs.md`, `rust/crates/domains/partnerships/src/figures/ratio_validation.rs.md`, `rust/crates/domains/partnerships/src/figures/reconciliation.rs.md`, `rust/crates/domains/partnerships/src/figures/residual_allocation.rs.md`, `rust/crates/domains/partnerships/src/figures/sacrificing_ratio.rs.md`, `rust/crates/domains/partnerships/src/figures/settlement_total.rs.md`, `rust/crates/domains/partnerships/src/figures/time_weighted_allocation.rs.md`.

Original acceptance reference: `rust/crates/domains/partnerships/PARTNERSHIPS-ACCEPTANCE-165.md#p03`. Proposed isolated fixture (NotRun): Two toy figure results have equal amounts but different basis/period IDs and one missing residual reference. Reader shows incomplete coverage, no allocation.

## Preserved archived future-split contract (NotRun)

### Ownership

This file owns the figures module surface contract for Partnerships `figures`. The planned target `src/figures/mod.rs` appears in the [pinned master](../PARTNERSHIPS-DESIGN.md) at source line 1822.

### Does not own

This file does not own Book membership grants, Accounting recognition, ledger posting or transfer of money. It does not issue legal or tax determinations.

### Invariants

Allocation uses closed period scope, approved ratios and explicit residual beneficiary or review policy. Do not overwrite a read source or infer statutory treatment. Expose the mapped local interfaces: `capital_deficiency.rs`, `commitment_total.rs`, `contribution_total.rs`, `entitlement_total.rs`, `gaining_ratio.rs`, `group_pool_binding.rs`, `proportional_allocation.rs`, `ratio_validation.rs`, `reconciliation.rs`, `residual_allocation.rs`, `sacrificing_ratio.rs`, `settlement_total.rs`, `time_weighted_allocation.rs`. Merely importing the module performs no persistence, notification or payment. Keep the [existing flat module](figures.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

### Integration

```text
approved prior-period figures and ratio edition
   ↓
figures module surface
   ↓
Accounting recognition and partner statements
```

Preserve original scoped source and exact evidence; promised, eligible, approved, observed receipt, applied allocation and independently confirmed posting are distinct.

### Scalability

No semantic limit is imposed on eligible figures module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

### Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

### Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

### Errors

Return `BasisNotApproved`, `AllocationOutOfBalance`, `JurisdictionUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

### Serialization

Version `period_ref`, `allocation_edition`, `input_receipt_refs`, `residual_rule`, `exact_money`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

### Testing

Apply [P03](../PARTNERSHIPS-ACCEPTANCE-165.md#p03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.


<!-- Proposed façade reconciliation; predecessor bytes preserved. -->

# Ownership

This file owns the documentary mapping of the current flat module `rust/crates/domains/partnerships/src/figures.rs` to the master-planned future façade `rust/crates/domains/partnerships/src/figures/mod.rs` (master `rust/crates/domains/partnerships/PARTNERSHIPS-DESIGN.md:1822`). The current flat module remains the single active implementation. Current source SHA-256: `9f7b50acac71fd093f7ed84fdc4b131dedd4d80870e93efebb9d437d0fce6e68`, predecessor design SHA-256: `bf35af9fbe6838888fd3cc59123beba1512aa6def619490f13b0f17451b03e64`. The current owner contract describes: Compute exact scoped partner shares under admitted ratios and common currency; reconcile residues explicitly.

The future façade is specified here in place, rather than adding a duplicate `mod.rs.md` beside active flat source. Exact master direct-child design closure: 13 of 13 paths present, inspected and hashed below. This is a proposed migration façade contract, not permission to move source or release runtime behavior.

# Does not own

This file does not own an additional implementation of the module, actual migration or authority change. Preserve the existing owner and all established cross-crate boundaries. Detailed semantics remain in the current flat contract and linked child contracts; the façade coordinates names and stable interface compatibility only.

# Invariants

- One active Rust module path for the existing family. Do not register both flat `figures.rs` and nested `mod.rs` as competing modules; code remains unchanged until the actual implementation migration has its own review and tests.
- Baseline source anchors (observed public or crate-visible declarations, not an assertion of exhaustive call-site compatibility): `partner_contribution` (L15), `total_capital` (L21), `partners_of` (L30), `group_pool_after` (L42).
- Every required direct child is explicitly accounted for. Parent routing may only expose reviewed child interfaces and must preserve existing exported meanings and record identities. A child document's presence is not evidence of execution.

# Integration

```text
existing callers and authoritative owner inputs
    ↓
figures flat-to-planned façade mapping
    ↓
reviewed future child contracts and unchanged owner outputs
```

Exact planned direct children, under the eventual implementation directory:

- [`contribution_total.rs.md`](figures/contribution_total.rs.md) (SHA-256 `67af7356d1732ba3c68a6f41330f1827d6641a2dfaacf689f1e83e939a141af4`).
- [`commitment_total.rs.md`](figures/commitment_total.rs.md) (SHA-256 `1b4e25b6a3e409cf764cc0ecfd58b1561c2474dc9e17eec87ac35f9d3a221f28`).
- [`entitlement_total.rs.md`](figures/entitlement_total.rs.md) (SHA-256 `cda590f46c5913c35aca4933a55ffcb8bbfff5d5270a28e33be683270ff698c4`).
- [`ratio_validation.rs.md`](figures/ratio_validation.rs.md) (SHA-256 `0a25c81e48c87de1a41fc5b202159e674c220c1541bf4338d649d8f44e4d0d48`).
- [`proportional_allocation.rs.md`](figures/proportional_allocation.rs.md) (SHA-256 `feaf745602c35c45ebb595f63bfc18620bc1aed2e8c11618e1e7e221d3e153c2`).
- [`residual_allocation.rs.md`](figures/residual_allocation.rs.md) (SHA-256 `2a48d71fa1b09505e43301cbc267b488dd32e0234bd72380f447b574cbe50e5c`).
- [`sacrificing_ratio.rs.md`](figures/sacrificing_ratio.rs.md) (SHA-256 `2deadbcb2fabaedd8041a35abc7850fa2e1c17d1c951187017282c52ae52d998`).
- [`gaining_ratio.rs.md`](figures/gaining_ratio.rs.md) (SHA-256 `fcd781f3decf426e4d8f93895b951de82c66fd89697ce229910f6caf3a5a4071`).
- [`time_weighted_allocation.rs.md`](figures/time_weighted_allocation.rs.md) (SHA-256 `690e4b3b646c90a10ca1c261365f0fdd915c38cf8eb5d71d71f6d905157b3213`).
- [`capital_deficiency.rs.md`](figures/capital_deficiency.rs.md) (SHA-256 `9f69c4ba53b615d135f16925b6e190a6ea9c3ec96a298a20bd2b1ac1ab33b2d2`).
- [`settlement_total.rs.md`](figures/settlement_total.rs.md) (SHA-256 `d49a8cddea37c21ccabd7e88e77a401bcce6ef706e341879f9c990b6d8b03aa0`).
- [`group_pool_binding.rs.md`](figures/group_pool_binding.rs.md) (SHA-256 `4ca3f6131915e9f42fcb2ac3d03ac7f433dbc0c85b1c832442a3178143832f2c`).
- [`reconciliation.rs.md`](figures/reconciliation.rs.md) (SHA-256 `ae6036e25a112b647e81fbe5349c9dda399288d9fc87e8da4c919adf73bfab6a`).

# Scalability

No semantic limit is imposed on valid module records or calls by this façade mapping. Existing observed physical budgets remain compatibility evidence rather than new semantic requirements; configurable work budgets, checked arithmetic and explicit incompleteness must preserve the module-specific child semantics.

# Determinism

Pin the existing source and contract revision, child digest set, caller inputs and owner outcome evidence before comparing a future façade. Maintain stable interface names and exact scoped operation identities; no arrival-order tie-break or silent default may change an existing meaning.

# Resource safety

Use only Safe Rust for future implementation. Keep the current module and linked owned child contracts unchanged during this documentary handoff. No active refactor, source move, backend change, external effect or operations are part of this specification. Run a separate dependency/build and resource-safety review before switching any module registration.

# Errors

Report missing child, unresolved existing export, changed signature, ambiguous route, conflicting owner or unavailable qualification separately. Do not treat a missing implementation or incomplete test as success. Keep the existing path selected if any future migration prerequisite remains unresolved.

# Serialization

The documentary façade mapping binds `current_source_path`, `source_sha256`, `planned_facade_path`, exact direct-child path/digest records, and versioned compatibility evidence. The future implementation must maintain existing wire/data representations until an explicitly reviewed versioned transition; no schema change is implied by moving declarations.

# Testing

**Proposed EXT142-FACADE-8829 (NotRun).** Compare the pinned `partner_contribution` declaration at source line 15 and all inventoried caller-visible names against the eventual nested façade in an isolated implementation candidate. Check the module-specific behavior described above and the exact child acceptance cases independently; preserve current public paths and qualified outputs, detect missing or duplicated exports, and assert only one Rust module registration is active. Existing local test names observed: `contributions_add_up_exactly`, `a_contribution_that_is_not_an_amount_is_refused` No source migration, build, or runtime acceptance was performed.
