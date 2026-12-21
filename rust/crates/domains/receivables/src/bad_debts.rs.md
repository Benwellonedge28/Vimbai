# bad_debts.rs design contract

**Batch 073 implementation handoff reconciliation.** Legacy recovery record/journal-shaped output is not a confirmed source credit or durable Ledger effect; cap new allocations against exact eligible written-off slice. See [operation contracts](../../../../../review/BATCH-073-OPERATION-INDEX.md) and [acceptance method](../../../../../review/BATCH-073-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Contract:** TRUST8-083 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/receivables/src/bad_debts.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Record qualified evidence of eligible outstanding debt and approved write-off proposal; Accounting/Ledger boundary confirms effect independently.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

ReceivableWriteOffStale refuses when settlement changes outstanding amount. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-083-A1

Retain original debt history while stale full write-off cannot route posting. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 113 readiness rider: Track write-off recovery against remaining historic capacity

[Review scope](../../../../../review/BATCH-113-SALE-STOCK-RECEIVABLES-PACKET.md). Existing design and scoped repository observations reconciled in this sale, stock and receivables packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `c9daa1e55e7da172259f4f98a05b86a9c8ae2c29`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Receivables historical adjustment and ledger owner

**Typed input and preconditions:** WriteOffRef, original amount, eligible receipt, exact remaining capacity, scoped OpId; pinned marks recovery done on accumulated threshold..

**Required result:** Apply only matching authorized recovery with independent durable receipt once; no new live invoice.

**Failure/no-effect boundary:** Never reset history, overrecover or consume duplicate evidence under new operation.

**Acceptance cases (NotRun):**

- B113-13-A: Historic write-off30 and eligible recovery10 leaves recovery capacity20 with live AR unchanged.
- B113-13-B: Duplicate external evidence under different operation cannot decrement again.


## recorded debt recovery summary provenance

### Ownership

This file owns the recorded debt recovery summary provenance for this scoped source reader. Retain existing compatibility behavior at pinned source line 139.

### Does not own

This file does not own creating business effects, approving accounting treatment, changing owner records or deciding a real customer outcome.

### Invariants

The pinned scoped aggregate requests up to 2,000 records and substitutes zero upon missing stored amount qualification. Preserve the old reader shape; distinguish observed zero from an absent amount and a bounded cut from complete evidence.

### Integration

~~~text
Synthetic scoped reader input and existing archive compatibility evidence
   ↓
recorded debt recovery summary provenance
   ↓
Qualified read result and local compatibility harness
~~~

### Scalability

Surface incomplete coverage at the configured read budget; do not silently invent unseen rows.

### Determinism

Freeze scope, request and source cutoff; retain independent evidence for each observed result.

### Resource safety

Use safe Rust, read-only fixture stores and bounded work. Trigger no third-party effects.

### Errors

Separate missing owner input, incompatible scope and incomplete coverage from a known empty read.

### Serialization

Preserve the original shape; qualify cut, content and observed coverage separately. No new source mutation.

### Testing

**Proposed; NotRun.** Compare one recorded zero with one missing synthetic amount under the same currency and period. Preserve compatibility aggregate and display missing input separately without calling bounded coverage complete.


## Candidate 120: future owner-local module boundary (design-only; NotRun)

The live flat source `src/bad_debts.rs` and its companion remain the sole active module. This preserves the proposed nested contract as an explicit future split, never an additional current module or runtime migration. Exact master path `rust/crates/domains/receivables/RECEIVABLES-DESIGN.md` line 1718; direct owner-local child documentation verified: bad_debt_registry.rs, bad_debt_reference.rs, original_receivable_binding.rs, bad_debt_context.rs, assessment/mod.rs, write_off/mod.rs, lifecycle/mod.rs. The migration is blocked until source, consumers and acceptance pass independently.

Bad debt reader retains original open item, supplied assessment status and independently recorded accounting effect reference. A write-off review note cannot qualify a posted amount.

Proposed acceptance (NotRun): Two hypothetical write-off records with identical amounts but one pending and one supplied owner receipt reference; readout preserves recorded statuses and original IDs without writing or approving anything.

Named existing case: `rust/crates/domains/receivables/RECEIVABLES-ACCEPTANCE-158.md#f` (NotRun).

### Ownership

This file owns the bad debts module surface contract for Receivables `bad_debts`. The planned target `src/bad_debts/mod.rs` appears in the [pinned master](../RECEIVABLES-DESIGN.md) at source line 1718.

### Does not own

This file does not own billing/issue authority, bank observations, provider settlement, Accounting recognition, Ledger posting, grants or external collection. It never moves money.

### Invariants

Keep estimated loss, allowance, approved write-off, extinguishment and recovered cash separately. Use qualified calculation owners and preserve independent authority for assignment. No legal, payment, credit or contract enforcement actions. Expose declared child interfaces: `assessment/`, `bad_debt_context.rs`, `bad_debt_reference.rs`, `bad_debt_registry.rs`, `lifecycle/`, `original_receivable_binding.rs`, `write_off/`. Import is inert and cannot approve or move money. Keep the [existing flat module](bad_debts.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

### Integration

```text
qualified exposure evidence and approved accounting policies
   ↓
bad debts module surface
   ↓
approved impairment, assignment and recovery review
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

### Scalability

No semantic limit is imposed on eligible bad debts module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

### Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

### Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

### Errors

Return `MethodUnqualified`, `RecoveryUnverified`, `WriteOffUnposted`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

### Serialization

Version `ExposureId`, `MethodEdition`, `SourceRef`, `OwnerApproval`, `Allowance`, `WriteOffRef`, `RecoveryReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

### Testing

Apply [F](../RECEIVABLES-ACCEPTANCE-158.md#f) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
