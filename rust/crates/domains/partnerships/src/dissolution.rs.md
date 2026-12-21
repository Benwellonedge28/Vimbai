# dissolution.rs design contract

**Contract:** TRUST9-065 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/partnerships/src/dissolution.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Model sourced liabilities and agreement restrictions at complete frozen cut; no funds distributed by simulation.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

DissolutionCoverageIncomplete stops qualified distribution. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-065-A1

Missing creditor balance isn't treated as zero; no transfer execution. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Creditor residual before dissolution distribution

### Ownership

This file owns creditor-level residual coverage and readiness to propose a distribution.

### Does not own

This file does not own routing money, waiving creditor claims, authorization or posting.

### Invariants

Legacy dissolve treats missing paid as owed and emits completed; never read these as qualified evidence. Deduct only confirmed applied amounts or separately authorized scoped waivers; enforce one application per receipt. Unknown creditor coverage or a positive residual under the governing agreement blocks an unrestricted residual proposal. Explicit zero and no evidence remain separate.

### Integration

~~~text
Frozen creditor obligations and qualified payment/waiver evidence
   ↓
Creditor residual before dissolution distribution
   ↓
Dissolution review and authorized reporting
~~~

### Scalability

Stream creditors and payments per scoped basis; uncovered creditor partitions block full coverage even if known creditors are clear.

### Determinism

Freeze creditor revision, Book, currency and original application IDs; preserve a traceable sum per creditor.

### Resource safety

Use exact Money and keep draft allocation free of external effects.

### Errors

UnverifiedPayment, CoverageIncomplete, CreditorResidualOpen.

### Serialization

Creditor and liability IDs; exact incurred, applied, waived and outstanding amounts; evidence status.

### Testing

**Proposed; NotRun.** USD 3,000 owed and no payment evidence leaves USD 3,000 outstanding. Verified application of USD 2,500 leaves USD 500 until separately authorized waiver or application.


## Reconciled future split — documentation only (NotRun)

The pinned active flat source `rust/crates/domains/partnerships/src/dissolution.rs` remains the sole current module. A nested `mod.rs` is a future plan only; no parallel module or source relocation is authorized. Preserve existing exports and all predecessor bytes.

Exact owning plan: [rust/crates/domains/partnerships/PARTNERSHIPS-DESIGN.md:1277](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/partnerships/PARTNERSHIPS-DESIGN.md#L1277).

Inert owner-local facade preserves original dissolution proceeding, supplied reviewed record and creditor/distribution outcome evidence references, no actual legal or financial determination. Import changes no financial or authority state. Exact direct Rust planned child contracts: dissolution_registry.rs, dissolution_reference.rs, dissolution_context.rs, dissolution_status.rs, dissolution_plan.rs, initiation/mod.rs, realisation/mod.rs, liabilities/mod.rs, distribution/mod.rs, insolvency/mod.rs, closure/mod.rs.

Exact direct child contracts: `rust/crates/domains/partnerships/src/dissolution/closure/mod.rs.md`, `rust/crates/domains/partnerships/src/dissolution/dissolution_context.rs.md`, `rust/crates/domains/partnerships/src/dissolution/dissolution_plan.rs.md`, `rust/crates/domains/partnerships/src/dissolution/dissolution_reference.rs.md`, `rust/crates/domains/partnerships/src/dissolution/dissolution_registry.rs.md`, `rust/crates/domains/partnerships/src/dissolution/dissolution_status.rs.md`, `rust/crates/domains/partnerships/src/dissolution/distribution/mod.rs.md`, `rust/crates/domains/partnerships/src/dissolution/initiation/mod.rs.md`, `rust/crates/domains/partnerships/src/dissolution/insolvency/mod.rs.md`, `rust/crates/domains/partnerships/src/dissolution/liabilities/mod.rs.md`, `rust/crates/domains/partnerships/src/dissolution/realisation/mod.rs.md`.

Original acceptance reference: `rust/crates/domains/partnerships/PARTNERSHIPS-ACCEPTANCE-165.md#p05`. Proposed isolated fixture (NotRun): Two mock dissolution records share title but differ case revision and settlement pointer coverage. Reader retains statuses without settling or deciding.

## Preserved archived future-split contract (NotRun)

### Ownership

This file owns the dissolution module surface contract for Partnerships `dissolution`. The planned target `src/dissolution/mod.rs` appears in the [pinned master](../PARTNERSHIPS-DESIGN.md) at source line 1277.

### Does not own

This file does not own Book membership grants, Accounting recognition, ledger posting or transfer of money. It does not issue legal or tax determinations.

### Invariants

An obligation, priority determination, payment proposal, confirmed payment and waiver are distinct; no residual distribution before outstanding creditors are resolved or independently reserved under approved terms. Expose the mapped local interfaces: `closure/`, `dissolution_context.rs`, `dissolution_plan.rs`, `dissolution_reference.rs`, `dissolution_registry.rs`, `dissolution_status.rs`, `distribution/`, `initiation/`, `insolvency/`, `liabilities/`, `realisation/`. Merely importing the module performs no persistence, notification or payment. Keep the [existing flat module](dissolution.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

### Integration

```text
approved dissolution or settlement plan and creditor confirmation
   ↓
dissolution module surface
   ↓
creditor reconciliation and Accounting
```

Preserve original scoped source and exact evidence; promised, eligible, approved, observed receipt, applied allocation and independently confirmed posting are distinct.

### Scalability

No semantic limit is imposed on eligible dissolution module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

### Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

### Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

### Errors

Return `SettlementUnverified`, `PriorityUnknown`, `DistributionBlocked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

### Serialization

Version `creditor_id`, `claim_priority`, `obligation_ref`, `verified_settlement_ref`, `exact_money`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

### Testing

Apply [P05](../PARTNERSHIPS-ACCEPTANCE-165.md#p05) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
