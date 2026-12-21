# groups.rs design contract

**Batch 066 implementation handoff reconciliation.** This pinned module owns Book-scoped community savings groups. Do not use its membership as a Company consolidation perimeter, source-data grant or posting authority. See [operation contracts](../../../../../review/BATCH-066-OPERATION-INDEX.md) and [acceptance method](../../../../../review/BATCH-066-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Contract:** TRUST9-067 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/partnerships/src/groups.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Group stable scoped partner IDs by effective affiliation; group presence does not grant access.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

PartnerGroupScopeMismatch prevents affiliation transfer. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-067-A1

Same display name in two entities remains two distinct membership references. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled implementation contract: Distinguish stored group payout rows from paid effects

### Ownership

This file owns read-only savings-group payout compatibility and independent proof of disbursement status.

### Does not own

This file does not own cash custody, paying members, owner authorizations, distribution execution or Ledger posting.

### Invariants

Pinned list_payouts reads up to 2000 Book-scoped stored rows and filters group ID; stored schedules, payout counts and cycle progression cannot certify disbursement. A qualified view admits only original eligible receipt evidence with scope/amount match and marks unavailable coverage explicitly.

### Integration

~~~text
BookScope, GroupId, stored payout schedule cut and independently verified receipt handles
   ↓
Distinguish stored group payout rows from paid effects
   ↓
Authorized savings-group report reviewer
~~~

### Scalability

Retain compatibility response limits; qualify full coverage only through bounded pages with verified cutoff.

### Determinism

Preserve original group and member identity, cycle and evidence cut rather than joining by displayed money alone.

### Resource safety

Check scoped visibility before returning payout metadata; do not execute transactions.

### Errors

ReceiptUnconfirmed or IncompleteCoverage leaves payout uncertain, not paid.

### Serialization

Versioned group, cycle and original scheduled payout ID; separate observed receipt and confirmation fields.

### Testing

**Proposed; NotRun.** Original profile GCX09: ending a cycle without payout remains unpaid or unknown. Rev176 P06: three USD20 pledges and only two verified receipts leave 40 confirmed and20 outstanding; a schedule row proposing60 supplies no proof of paid payout.


## Reconciled future split — documentation only (NotRun)

The pinned active flat source `rust/crates/domains/partnerships/src/groups.rs` remains the sole current module. A nested `mod.rs` is a future plan only; no parallel module or source relocation is authorized. Preserve existing exports and all predecessor bytes.

Exact owning plan: [rust/crates/domains/partnerships/PARTNERSHIPS-DESIGN.md:1482](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/partnerships/PARTNERSHIPS-DESIGN.md#L1482).

Inert owner-local facade preserves original group identity, pool/contribution/schedule/payout records and independently supplied owner evidence. Import changes no financial or authority state. Exact direct Rust planned child contracts: group_registry.rs, group_reference.rs, group_definition.rs, group_status.rs, group_agreement.rs, classifications/mod.rs, members/mod.rs, schedules/mod.rs, cycles/mod.rs, contributions/mod.rs, pool/mod.rs, payouts/mod.rs, mutual_assistance/mod.rs, lending/mod.rs, governance/mod.rs.

Exact direct child contracts: `rust/crates/domains/partnerships/src/groups/classifications/mod.rs.md`, `rust/crates/domains/partnerships/src/groups/contributions/mod.rs.md`, `rust/crates/domains/partnerships/src/groups/cycles/mod.rs.md`, `rust/crates/domains/partnerships/src/groups/governance/mod.rs.md`, `rust/crates/domains/partnerships/src/groups/group_agreement.rs.md`, `rust/crates/domains/partnerships/src/groups/group_definition.rs.md`, `rust/crates/domains/partnerships/src/groups/group_reference.rs.md`, `rust/crates/domains/partnerships/src/groups/group_registry.rs.md`, `rust/crates/domains/partnerships/src/groups/group_status.rs.md`, `rust/crates/domains/partnerships/src/groups/lending/mod.rs.md`, `rust/crates/domains/partnerships/src/groups/members/mod.rs.md`, `rust/crates/domains/partnerships/src/groups/mutual_assistance/mod.rs.md`, `rust/crates/domains/partnerships/src/groups/payouts/mod.rs.md`, `rust/crates/domains/partnerships/src/groups/pool/mod.rs.md`, `rust/crates/domains/partnerships/src/groups/schedules/mod.rs.md`.

Original acceptance reference: `rust/crates/domains/partnerships/PARTNERSHIPS-ACCEPTANCE-165.md#p06`. Proposed isolated fixture (NotRun): Two synthetic group records share nickname but distinct original identity and contribution reference; one payout only requested. Reader preserves states and no funds moved.

## Preserved archived future-split contract (NotRun)

### Ownership

This file owns the groups module surface contract for Partnerships `groups`. The planned target `src/groups/mod.rs` appears in the [pinned master](../PARTNERSHIPS-DESIGN.md) at source line 1482.

### Does not own

This file does not own Book membership grants, Accounting recognition, ledger posting or transfer of money. It does not issue legal or tax determinations.

### Invariants

Voting, schedule, pool contribution and actual payout remain separate. Only eligible, confirmed contributions affect available pool; no transfer execution by Partnerships. Expose the mapped local interfaces: `classifications/`, `contributions/`, `cycles/`, `governance/`, `group_agreement.rs`, `group_definition.rs`, `group_reference.rs`, `group_registry.rs`, `group_status.rs`, `lending/`, `members/`, `mutual_assistance/`, `payouts/`, `pool/`, `schedules/`. Merely importing the module performs no persistence, notification or payment. Keep the [existing flat module](groups.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

### Integration

```text
approved venture or group rules and participant facts
   ↓
groups module surface
   ↓
group-cycle projection and authorized reconciliation
```

Preserve original scoped source and exact evidence; promised, eligible, approved, observed receipt, applied allocation and independently confirmed posting are distinct.

### Scalability

No semantic limit is imposed on eligible groups module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

### Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

### Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

### Errors

Return `ContributionUnverified`, `VoteScopeMismatch`, `PayoutUnconfirmed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

### Serialization

Version `pool_id`, `cycle_id`, `participant_scope`, `payout_revision`, `owner_effect_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

### Testing

Apply [P06](../PARTNERSHIPS-ACCEPTANCE-165.md#p06) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
