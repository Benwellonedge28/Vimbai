# revaluation.rs design contract

**Contract:** TRUST9-069 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/partnerships/src/revaluation.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Propose exact difference from eligible asset and qualified valuation editions; Accounting interprets and owner posts.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

PartnerValuationBasisChanged blocks stale plan. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-069-A1

100 to 130 yields proposed 30 without ledger write. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Valuation basis is not an ownership transition

### Ownership

This file owns traceable value-difference inputs for a partner change proposal.

### Does not own

This file does not own register mutation, account selection, Recognition or Ledger posting.

### Invariants

Keep legacy generated journal drafts and short references as compatibility display only. A valuation proposal references exact asset revision, observation and target agreement edition, with explicit no-change when old and new values match. Conflicting valuation revisions require a new comparison and approval linkage, not reuse of earlier approval; no valuation changes ownership by itself.

### Integration

~~~text
Asset value evidence and agreement cutoff
   ↓
Valuation basis is not an ownership transition
   ↓
Partnership transition review and Accounting
~~~

### Scalability

Page per asset with scoped revision proof and explicit unresolved lines.

### Determinism

Old and new values, valuation source, basis edition and effective date identify the proposed difference.

### Resource safety

Use exact Money and publish drafts separately from confirmed effects.

### Errors

ValuationBasisChanged, AssetLinkMismatch, TransitionUnapproved.

### Serialization

Asset and valuation revision, currency, exact delta, intended agreement edition and outcome.

### Testing

**Proposed; NotRun.** A July assessment rises USD 30 with approval still missing, then is corrected to USD 25: prior proposal stays historical and neither becomes effective ownership. Equal old and new values yield no qualified journal proposal.


## Reconciled future split — documentation only (NotRun)

The pinned active flat source `rust/crates/domains/partnerships/src/revaluation.rs` remains the sole current module. A nested `mod.rs` is a future plan only; no parallel module or source relocation is authorized. Preserve existing exports and all predecessor bytes.

Exact owning plan: [rust/crates/domains/partnerships/PARTNERSHIPS-DESIGN.md:1073](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/partnerships/PARTNERSHIPS-DESIGN.md#L1073).

Inert owner-local facade preserves source valuation-basis/cut descriptor and supplied result-review evidence, not independent valuation or accounting treatment. Import changes no financial or authority state. Exact direct Rust planned child contracts: revaluation_registry.rs, revaluation_request.rs, revaluation_context.rs, revaluation_date.rs, revaluation_snapshot.rs, assets/mod.rs, liabilities/mod.rs, allocation/mod.rs, execution/mod.rs.

Exact direct child contracts: `rust/crates/domains/partnerships/src/revaluation/allocation/mod.rs.md`, `rust/crates/domains/partnerships/src/revaluation/assets/mod.rs.md`, `rust/crates/domains/partnerships/src/revaluation/execution/mod.rs.md`, `rust/crates/domains/partnerships/src/revaluation/liabilities/mod.rs.md`, `rust/crates/domains/partnerships/src/revaluation/revaluation_context.rs.md`, `rust/crates/domains/partnerships/src/revaluation/revaluation_date.rs.md`, `rust/crates/domains/partnerships/src/revaluation/revaluation_registry.rs.md`, `rust/crates/domains/partnerships/src/revaluation/revaluation_request.rs.md`, `rust/crates/domains/partnerships/src/revaluation/revaluation_snapshot.rs.md`.

Original acceptance reference: `rust/crates/domains/partnerships/PARTNERSHIPS-ACCEPTANCE-165.md#p04`. Proposed isolated fixture (NotRun): Two dummy revaluation results share amount but cite different supplied basis and cut IDs, one missing review. Reader preserves reported placeholders and no journal.

## Preserved archived future-split contract (NotRun)

### Ownership

This file owns the revaluation module surface contract for Partnerships `revaluation`. The planned target `src/revaluation/mod.rs` appears in the [pinned master](../PARTNERSHIPS-DESIGN.md) at source line 1073.

### Does not own

This file does not own Book membership grants, Accounting recognition, ledger posting or transfer of money. It does not issue legal or tax determinations.

### Invariants

Receipt or valuation does not confer title; apply only the approved scope at valid time. Prior edition and pending disputes stay visible. Expose the mapped local interfaces: `allocation/`, `assets/`, `execution/`, `liabilities/`, `revaluation_context.rs`, `revaluation_date.rs`, `revaluation_registry.rs`, `revaluation_request.rs`, `revaluation_snapshot.rs`. Merely importing the module performs no persistence, notification or payment. Keep the [existing flat module](revaluation.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

### Integration

```text
approved partner event and valuation references
   ↓
revaluation module surface
   ↓
partner registry, Accounting and successor review
```

Preserve original scoped source and exact evidence; promised, eligible, approved, observed receipt, applied allocation and independently confirmed posting are distinct.

### Scalability

No semantic limit is imposed on eligible revaluation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

### Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

### Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

### Errors

Return `InterestRevisionConflict`, `ValuationUnqualified`, `SuccessionAuthorityMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

### Serialization

Version `change_id`, `interest_revision`, `effective_interval`, `valuation_ref`, `affected_partner_set`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

### Testing

Apply [P04](../PARTNERSHIPS-ACCEPTANCE-165.md#p04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
