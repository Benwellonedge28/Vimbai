# dissolution.rs design contract

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

A partnership is ended.

| Rule | Where it is tested |
| --- | --- |
| An amount that cannot be read is refused and nothing is kept | `a_share_that_cannot_be_read_stops_the_dissolution` |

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


<!-- Proposed façade reconciliation; predecessor bytes preserved. -->

# Ownership

This file owns the documentary mapping of the current flat module `rust/crates/domains/partnerships/src/dissolution.rs` to the master-planned future façade `rust/crates/domains/partnerships/src/dissolution/mod.rs` (master `rust/crates/domains/partnerships/PARTNERSHIPS-DESIGN.md:1277`). The current flat module remains the single active implementation. Current source SHA-256: `56919252e10f4dc0b25c6b534f60d6b0ef920ad2fed9437499a2a79b599e8669`, predecessor design SHA-256: `5b5edd2de900704667d6c4d825276eb17d098983f9ce9916785463e1c04e415b`. The current owner contract describes: Model sourced liabilities and agreement restrictions at complete frozen cut; no funds distributed by simulation.

The future façade is specified here in place, rather than adding a duplicate `mod.rs.md` beside active flat source. Exact master direct-child design closure: 5 of 5 paths present, inspected and hashed below. This is a proposed migration façade contract, not permission to move source or release runtime behavior.

# Does not own

This file does not own an additional implementation of the module, actual migration or authority change. Preserve the existing owner and all established cross-crate boundaries. Detailed semantics remain in the current flat contract and linked child contracts; the façade coordinates names and stable interface compatibility only.

# Invariants

- One active Rust module path for the existing family. Do not register both flat `dissolution.rs` and nested `mod.rs` as competing modules; code remains unchanged until the actual implementation migration has its own review and tests.
- Baseline source anchors (observed public or crate-visible declarations, not an assertion of exhaustive call-site compatibility): `dissolve` (L28), `list_dissolutions` (L130), `get_dissolution` (L139).
- Every required direct child is explicitly accounted for. Parent routing may only expose reviewed child interfaces and must preserve existing exported meanings and record identities. A child document's presence is not evidence of execution.

# Integration

```text
existing callers and authoritative owner inputs
    ↓
dissolution flat-to-planned façade mapping
    ↓
reviewed future child contracts and unchanged owner outputs
```

Exact planned direct children, under the eventual implementation directory:

- [`dissolution_registry.rs.md`](dissolution/dissolution_registry.rs.md) (SHA-256 `98ef495f60610b36898b8bebcb06d6fab41700a06856bf9fe25ab1694176710c`).
- [`dissolution_reference.rs.md`](dissolution/dissolution_reference.rs.md) (SHA-256 `452969fc08ed334b112d8a0d69987a432bf73aeef3ae552e5ed4876ccdb0bad0`).
- [`dissolution_context.rs.md`](dissolution/dissolution_context.rs.md) (SHA-256 `b6dae3fffbf29328788fe49f52e79fc861ada0b28b746332c24cc6280d9ae3e2`).
- [`dissolution_status.rs.md`](dissolution/dissolution_status.rs.md) (SHA-256 `470035fabc6c605f64344fb93611102fc0bd804e5d2f426355d3dde3fe90fa33`).
- [`dissolution_plan.rs.md`](dissolution/dissolution_plan.rs.md) (SHA-256 `3cfabf802570714f4e0b4a659ea50541dac5cb849b5b130110acc224260f17b8`).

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

**Proposed EXT142-FACADE-8828 (NotRun).** Compare the pinned `dissolve` declaration at source line 28 and all inventoried caller-visible names against the eventual nested façade in an isolated implementation candidate. Check the module-specific behavior described above and the exact child acceptance cases independently; preserve current public paths and qualified outputs, detect missing or duplicated exports, and assert only one Rust module registration is active. Existing local test names observed: `a_realised_asset_split_keeps_the_profit_and_the_loss_apart`, `an_asset_sold_at_book_value_is_neither_a_profit_nor_a_loss`, `a_creditor_paid_less_carries_the_discount_it_was_given`, `a_dissolution_the_caller_does_not_hold_is_an_error_body_not_a_miss`, `a_dissolution_without_a_partnership_is_refused` No source migration, build, or runtime acceptance was performed.
