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
