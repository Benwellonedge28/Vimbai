# accruals.rs design contract

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

| Rule | Where it is tested |
| --- | --- |
| A prepaid month is used up in the money that was paid, so the prepaid account comes to nothing. Lists are in the present money | `a_prepaid_month_is_used_up_in_the_money_that_was_paid` in `rust/apps/api-server/tests/money_of_the_book_http.rs` |

The cash side of an accrual is in the currency of the document, or else of the Book. Until 2026-12-27 a repeated request without a document was taken to be in dollars. This change has no test of its own; the tests in this file cover the rest.

**Batch 074 implementation handoff reconciliation.** Preserve the existing accrual administration while qualifying exact prior interest basis separately from lease installment scheduling. See [operation contracts](../../../../../review/BATCH-074-OPERATION-INDEX.md) and [acceptance method](../../../../../review/BATCH-074-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Contract:** TRUST7-030 · **Owner lane:** Accounting · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/accruals.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Build accrued proposal from exact obligation basis, covered dates and prior receipts; reversal separate.

## Boundary and compatibility

Accounting owns interpretation and posting proposals. Reuse Common Money and Calculations contracts; no duplicate posting authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

AccrualOverlapConflict blocks double coverage. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-030-A1

Renamed schedule cannot reaccrue already covered interval. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 101 readiness rider: Legacy marker repair without replay

[Review scope](../../../../../review/BATCH-101-READINESS-DEPTH.md). Source-path identity: pinned blob `7ab40d83ff61a2f4c4705271742092f341391c69`. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Accounting owns estimate/contra interpretation; Journal receipt owner resolves ambiguous effect.

**Typed input and preconditions:** OriginalAccrualId, ReversalOpId, AuthoritativeReceiptProof, LegacyMarkerVersion.

**Required result:** Adopt qualified prior journal and repair metadata only by separate authorized compare-and-set when needed.

**Failure/no-effect boundary:** Marker absence does not authorize duplicate reversal; multiple matching receipts quarantine.

**Acceptance cases (NotRun):**

- B101-12-A: Legacy USD90 reversal exists but marker missing: repair only.
- B101-12-B: Marker exists but journal absent or illegible remains unverified.


## Batch 104 readiness rider: Reverse accrual once despite replay or close

[Review scope](../../../../../review/BATCH-104-REPORT-PUBLICATION-PERIOD-CLOSE.md). Existing design and scoped repository observations reconciled in this reporting and period-close packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `7ab40d83ff61a2f4c4705271742092f341391c69`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Accounting owns lifecycle; Ledger Services owns reversible effect.

**Typed input and preconditions:** AccrualId, OriginalReceipt, ReversalBusinessDate, ExpectedGeneration, OpId and digest.

**Required result:** Commit linkage and reversal under one qualified receipt. Authorized same-input replay after close returns original durable outcome without running new posting.

**Failure/no-effect boundary:** Changed date is conflict. Fallback separate link update is not proof of qualified atomic success.

**Acceptance cases (NotRun):**

- B104-14-A: Exact replay after close returns original receipt and unchanged journal count.
- B104-14-B: Crash after successful commit and before response resolves existing linkage and effect by OpId; no second reversal.


## Batch 114 readiness rider: Match late supplier bill without charging the estimate twice

[Review scope](../../../../../review/BATCH-114-PURCHASE-PAYABLES-PACKET.md). Existing design and scoped repository observations reconciled in this purchase and payables packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `7ab40d83ff61a2f4c4705271742092f341391c69`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Accounting pairs estimate and bill; ledger commits effects

**Typed input and preconditions:** BookScope, accrual receipt, approved reversal date, invoice evidence, exact amounts, period fence and independent OpIds. Pinned reversal and prepayment already have separate journal semantics..

**Required result:** Retain original estimate/reversal plus separately admitted bill. Preserve differences, original periods and posted owner receipts. Pending reversal withholds the qualified combined analysis.

**Failure/no-effect boundary:** Do not modify original estimate, attach tax to estimate, or mark reversal from bill receipt alone.

**Acceptance cases (NotRun):**

- B114-01-A: P1 estimate90 then P2 reversal90 and separately posted bill100 produces P2 incremental expense10 and AP100.
- B114-01-B: Lost reply after reversal returns original receipt, not a second reversal and no changed prior close.


## Estimate reversal matched to a later qualified bill

### Ownership

This file owns recognition of a linked accrual adjustment and explained variance.

### Does not own

This file does not own accepting supplier bill evidence, transferring funds or issuing Ledger Core receipts.

### Invariants

Retain the existing reversal recovery surface. Bind protected reversal to the original accrual receipt and later approved supplier bill basis, not equal amount or period text. Preserve the original amount and show the variance separately; recognition of the bill and reversal must be independent verified effects. Do not reopen a closed period silently.

### Integration

~~~text
Accrual receipt and authorised later bill link
   ↓
Estimate reversal matched to a later qualified bill
   ↓
Accounting balances and Ledger Services submission
~~~

### Scalability

Reconcile the approved portion per source and period with bounded exact reads, not a recent-page search.

### Determinism

Pin exact accrual/bill relationship, policy revision, original reversal identity and reporting cut.

### Resource safety

A lost reply requires original receipt verification; do not reissue a reversal or mutate refreshed historical results.

### Errors

AccrualLinkMismatch, ReversalUnresolved, ClosedPeriodRequiresDecision.

### Serialization

Accrual/bill/reversal IDs, exact signed variance and disposition, period and evidence refs.

### Testing

**Proposed; NotRun.** USD 100 accrued and USD 120 bill: preserve both sources, one USD 100 reversal and USD 20 variance; lost reply cannot duplicate reversal.


---

## Candidate 112: planned canonical flat-root migration design

# Ownership

This file owns the proposed Accounting contract for `src/accruals/mod.rs`, listed in the [pinned design](../ACCOUNTING-DESIGN.md). Route accrual, deferral, prepayment and reversal commands by obligation identity; a future directory root must replace the flat module without adding a second compiled root.

No implementation file exists at the verified revision. [accruals.rs](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/accounting/src/accruals.rs): Record-accrual uses an ACR reference built from period and expense account; the atomic receipt route returns through the posting receipt, while the compatibility route writes the journal before its subsidiary record.

Future planned module rust/crates/domains/accounting/src/accruals/mod.rs represented here in existing flat source companion; no parallel root or runtime migration. [Pinned master](../ACCOUNTING-DESIGN.md) line 914.

# Does not own

This file does not own source-domain facts, exact-money types (Common), arithmetic primitives (Calculations), authoritative posting or receipts (Ledger Core and Ledger Services), transport, tenant permissions or database durability.

# Invariants

Accept the authorized Book scope and a versioned command or query carrying the applicable subset of `ObligationId, ServiceWindow, EstimateRevision, Money, MatchId`. Route accrual, deferral, prepayment and reversal commands by obligation identity; a future directory root must replace the flat module without adding a second compiled root. Exhibit the source cut and policy revision in the result. For journal-producing behavior, return a typed intent or the verified original outcome; projection-only behavior produces no financial mutation. Preserve the flat module and existing routes until parity is demonstrated. At cutover, only one Rust module root implements each path family.

Reconciliation rule: The planned composition facade retains obligation identity, estimate revision and separate observed receipt and recognition metadata, without changing active flat source. Exact direct child designs: `accrued_expenses/mod.rs.md`, `accrued_income/mod.rs.md`, `deferred_income/mod.rs.md`, `lifecycle/mod.rs.md`, `measurement.rs.md`, `prepayments/mod.rs.md`, `recognition.rs.md`, `schedules.rs.md`.

# Integration

```text
Qualified incurred-cost and performance evidence
   ↓
Accounting accruals/mod
   ↓
Accounting journal intent or accrual read view
```

Bind Book scope, operation or query key and source revision before eligibility checks. Only Ledger Services may supply durable posting confirmation; absence keeps the state unresolved.

# Scalability

No semantic limit is imposed on the number of Books, source records or evidence revisions. Process ordered pages at a fixed cut; if the configured work budget is exhausted return a continuation, never a final partial result.

# Determinism

For `accruals/mod`, identical scope, applicable typed inputs, source cut and policy produce identical decisions. Use effective-date order with stable source ID as tie-break where policy permits; unresolved ambiguity is a conflict. Do not use wall-clock or delivery order as policy.

# Resource safety

Use safe Rust. Bound queued work and per-page allocations by configured budgets and make cancellation resumable at the last completed boundary. If interruption follows submission, reconcile the original outcome before retrying.

# Errors

Keep these domain conditions distinguishable: Missing service evidence; unrelated actual bill; unknown original posting. Reject invalid input and scope mismatch without any side effect. Mark conflicts non-retryable until revision resolution, and preserve the original operation ID on uncertain outcomes.

# Serialization

For persisted own-state and interoperable results use an explicitly versioned schema for the applicable fields `ObligationId, ServiceWindow, EstimateRevision, Money, MatchId`. Encode exact amounts using Common representations, preserve unit identity and the distinction between zero, absent and unsupported; never downcast to binary floating point or change legacy wire fields in place.

# Testing

File-specific proposed acceptance (NotRun): A synthetic accrual estimate E1 and observed receipt R1 reference the same obligation independently; assert named child set and no newly inferred journal or replacement of prior result.

Use the [ACC104-01 acceptance case](../ACCOUNTING-CUTOVER-ACCEPTANCE-104.md#acc104-01) for the end-to-end boundary. Add module-level checks for this specific rule: Route accrual, deferral, prepayment and reversal commands by obligation identity; a future directory root must replace the flat module without adding a second compiled root. Include at least one negative case from Errors; compare causal IDs and effects, not only totals. New contract tests are NotRun; existing test results cover the unchanged source only.


<!-- Proposed façade reconciliation; predecessor bytes preserved. -->

# Ownership

This file owns the documentary mapping of the current flat module `rust/crates/domains/accounting/src/accruals.rs` to the master-planned future façade `rust/crates/domains/accounting/src/accruals/mod.rs` (master `rust/crates/domains/accounting/ACCOUNTING-DESIGN.md:914`). The current flat module remains the single active implementation. Current source SHA-256: `c08c10c3f99a8603ded2f3d60b47d8f56cb7603ed484fd0a6fcb55d0ce0a8a24`, predecessor design SHA-256: `74bf9277ad67b7a6f13e58b8863a9d3e5f573ef26ccb67564ac55f39b8b327dd`. The current owner contract describes: Build accrued proposal from exact obligation basis, covered dates and prior receipts; reversal separate.

The future façade is specified here in place, rather than adding a duplicate `mod.rs.md` beside active flat source. Exact master direct-child design closure: 8 of 8 paths present, inspected and hashed below. This is a proposed migration façade contract, not permission to move source or release runtime behavior.

# Does not own

This file does not own an additional implementation of the module, actual migration or authority change. Preserve the existing owner and all established cross-crate boundaries. Detailed semantics remain in the current flat contract and linked child contracts; the façade coordinates names and stable interface compatibility only.

# Invariants

- One active Rust module path for the existing family. Do not register both flat `accruals.rs` and nested `mod.rs` as competing modules; code remains unchanged until the actual implementation migration has its own review and tests.
- Baseline source anchors (observed public or crate-visible declarations, not an assertion of exhaustive call-site compatibility): `committed_accrual` (L99), `record_accrual` (L157), `committed_accrual_reversal` (L418), `reverse_accrual` (L439), `list_accruals` (L494), `committed_prepayment` (L688), `record_prepayment` (L703), `committed_prepayment_release` (L1098), `release_prepayment` (L1116), `list_prepayments` (L1630).
- Every required direct child is explicitly accounted for. Parent routing may only expose reviewed child interfaces and must preserve existing exported meanings and record identities. A child document's presence is not evidence of execution.

# Integration

```text
existing callers and authoritative owner inputs
    ↓
accruals flat-to-planned façade mapping
    ↓
reviewed future child contracts and unchanged owner outputs
```

Exact planned direct children, under the eventual implementation directory:

- [`recognition.rs.md`](accruals/recognition.rs.md) (SHA-256 `010a8b51ce4124132e8cd47beb6b8a9592f88e1f255fa58b5de2e6edf5df1cfd`).
- [`measurement.rs.md`](accruals/measurement.rs.md) (SHA-256 `d04653af280a0186490ac70930177d366271e612a585609a7a666d2abf85e30d`).
- [`schedules.rs.md`](accruals/schedules.rs.md) (SHA-256 `45aa66610902f371a75b7d2ba1a5afc3c2cf064adae4bf38a5eb49e6fa5324a0`).
- [`mod.rs.md`](accruals/accrued_income/mod.rs.md) (SHA-256 `ea9cd8a7bbce2c539a50ec21583c3ceecc5d3394579ff06c9919bddc0d208c0b`).
- [`mod.rs.md`](accruals/accrued_expenses/mod.rs.md) (SHA-256 `127511e0dc3e70345c4578749952426b4905409af8c02ba0915586f092f6c235`).
- [`mod.rs.md`](accruals/prepayments/mod.rs.md) (SHA-256 `a21c09a4c910d33f3fb7ea3fdf2b513f660d4c693e978f88ea6509a518da8a49`).
- [`mod.rs.md`](accruals/deferred_income/mod.rs.md) (SHA-256 `a1fac9ebe897288242fe4233c5ce541b955034a69d994a60e58c8eba458052c4`).
- [`mod.rs.md`](accruals/lifecycle/mod.rs.md) (SHA-256 `13f341fba9a2681a58fff07ccf8c09d95734c386cf70e8c7004ede1958d35d63`).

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

**Proposed EXT142-FACADE-4268 (NotRun).** Compare the pinned `committed_accrual` declaration at source line 99 and all inventoried caller-visible names against the eventual nested façade in an isolated implementation candidate. Check the module-specific behavior described above and the exact child acceptance cases independently; preserve current public paths and qualified outputs, detect missing or duplicated exports, and assert only one Rust module registration is active. Existing local test names observed: `an_accrual_charges_the_month_and_owes_the_cost`, `reversing_an_accrual_undoes_it_without_editing_it`, `the_same_estimate_cannot_be_taken_back_twice`, `the_same_month_of_the_same_cost_cannot_be_accrued_twice`, `an_accrual_of_nothing_and_a_missing_month_are_refused`, `a_closed_month_is_refused_for_an_accrual`, `a_book_without_an_accrual_account_says_which_one_is_missing`, `a_year_paid_up_front_is_an_asset_and_the_money_is_recorded_leaving`, `the_months_are_split_exactly_and_add_back_to_what_was_paid`, `releasing_a_month_makes_its_share_a_cost`, `the_same_month_cannot_be_released_twice`, `a_month_outside_the_cover_has_nothing_to_release`, `a_prepayment_without_months_or_a_reference_is_refused`, `what_is_still_to_be_used_is_stated_on_each_prepayment` No source migration, build, or runtime acceptance was performed.
