# bad_debts.rs design contract

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Debts written off, and what came back of them since.

| Rule | Where it is tested |
| --- | --- |
| The summary adds up every debt of the Book, however many there are | Not tested in this file; the reading itself is, by `a_page_seeks_from_a_place_rather_than_counting_from_the_top` in the database part |
| An amount that cannot be read gives an error that names the record; it no longer counts as zero | `an_amount_that_cannot_be_read_is_an_error_and_a_missing_one_is_zero` in `amounts.rs` |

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


<!-- Proposed façade reconciliation; predecessor bytes preserved. -->

# Ownership

This file owns the documentary mapping of the current flat module `rust/crates/domains/receivables/src/bad_debts.rs` to the master-planned future façade `rust/crates/domains/receivables/src/bad_debts/mod.rs` (master `rust/crates/domains/receivables/RECEIVABLES-DESIGN.md:1718`). The current flat module remains the single active implementation. Current source SHA-256: `519e08e6223d1c5fae1678b25319bade367e2dccedbc436edb981626132449cc`, predecessor design SHA-256: `c65317e8127914cbaee7d6470d426f8fd4b449eff18838e212617284fb999e14`. The current owner contract describes: Record qualified evidence of eligible outstanding debt and approved write-off proposal; Accounting/Ledger boundary confirms effect independently.

The future façade is specified here in place, rather than adding a duplicate `mod.rs.md` beside active flat source. Exact master direct-child design closure: 4 of 4 paths present, inspected and hashed below. This is a proposed migration façade contract, not permission to move source or release runtime behavior.

# Does not own

This file does not own an additional implementation of the module, actual migration or authority change. Preserve the existing owner and all established cross-crate boundaries. Detailed semantics remain in the current flat contract and linked child contracts; the façade coordinates names and stable interface compatibility only.

# Invariants

- One active Rust module path for the existing family. Do not register both flat `bad_debts.rs` and nested `mod.rs` as competing modules; code remains unchanged until the actual implementation migration has its own review and tests.
- Baseline source anchors (observed public or crate-visible declarations, not an assertion of exhaustive call-site compatibility): `register_debt` (L41), `get_bad_debt` (L66), `list_bad_debts` (L75), `record_recovery` (L84), `recovery_summary` (L139).
- Every required direct child is explicitly accounted for. Parent routing may only expose reviewed child interfaces and must preserve existing exported meanings and record identities. A child document's presence is not evidence of execution.

# Integration

```text
existing callers and authoritative owner inputs
    ↓
bad_debts flat-to-planned façade mapping
    ↓
reviewed future child contracts and unchanged owner outputs
```

Exact planned direct children, under the eventual implementation directory:

- [`bad_debt_registry.rs.md`](bad_debts/bad_debt_registry.rs.md) (SHA-256 `e80f69508cc743a0d648e1301a969696d45b97e7604094e3ad35aaad6a7fdf1c`).
- [`bad_debt_reference.rs.md`](bad_debts/bad_debt_reference.rs.md) (SHA-256 `27b5032a31c3f241c23cc58421902ac0771fbfce74018e4f5ef3c1c782592a90`).
- [`original_receivable_binding.rs.md`](bad_debts/original_receivable_binding.rs.md) (SHA-256 `ae7df3bad82a5a5135dd29a21b947d18ceb8e4afe297e61998e9cc97fb18a7fb`).
- [`bad_debt_context.rs.md`](bad_debts/bad_debt_context.rs.md) (SHA-256 `b160189f6aaccdd09344963b32d0adca2968700a25c0d41221a02b462090f072`).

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

**Proposed EXT142-FACADE-9223 (NotRun).** Compare the pinned `register_debt` declaration at source line 41 and all inventoried caller-visible names against the eventual nested façade in an isolated implementation candidate. Check the module-specific behavior described above and the exact child acceptance cases independently; preserve current public paths and qualified outputs, detect missing or duplicated exports, and assert only one Rust module registration is active. Existing local test names observed: `a_newly_written_off_debt_is_unrecovered_and_pending`, `a_partial_recovery_stays_partial_until_the_write_off_is_matched`, `a_recovery_that_matches_the_write_off_completes_the_debt`, `a_completed_debt_is_not_banked_twice`, `the_summary_counts_only_incomplete_debts_as_still_owed`, `a_book_with_nothing_written_off_reports_a_rate_of_nil_rather_than_dividing`, `a_debt_the_caller_does_not_hold_is_a_miss` No source migration, build, or runtime acceptance was performed.
