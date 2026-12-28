# periods.rs design contract

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Closing and opening the months of a Book.

| Rule | Where it is tested |
| --- | --- |
| A Book whose year starts on the 15th closes from the 15th to the 14th, and a whole month is then refused with the right names | `a_book_whose_year_starts_on_the_15th_closes_from_the_15th_to_the_14th` |

**Batch 074 implementation handoff reconciliation.** Separate effective lease and Accounting posting dates; late amendments require separately eligible action, not automatic period reopening. See [operation contracts](../../../../../review/BATCH-074-OPERATION-INDEX.md) and [acceptance method](../../../../../review/BATCH-074-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 061 implementation handoff reconciliation.** Keep legacy date, status and history semantics; the pilot distinguishes advisory close observation from durable ledger fence. See [operation contracts](../../../../../review/BATCH-061-OPERATION-INDEX.md) and [acceptance method](../../../../../review/BATCH-061-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Contract:** TRUST6-036 · **Owner lane:** Accounting · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/periods.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Bind exact Book, effective date and period generation at proposal and recheck using effect boundary before commit.

## Boundary and compatibility

Accounting owns interpretation and posting proposals. Reuse Common Money and Calculations contracts; no duplicate posting authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

PeriodGenerationChanged refuses stale period admission. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-036-A1

Approved staging while open cannot post after a governing close commits. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 101 readiness rider: Commit-time period fence

[Review scope](../../../../../review/BATCH-101-READINESS-DEPTH.md). Source-path identity: pinned blob `2d2afa96bc81e0bc0dd7dd28d484d383a4c75fe3`. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Accounting owns business period decision, coordinated under durable writer ordering.

**Typed input and preconditions:** OccurrenceDate, EffectiveDate, CalendarRev, PeriodFence, Approval.

**Required result:** Validate effective-date fence at commit and preserve both dates.

**Failure/no-effect boundary:** If close wins ordering, reject without effect. Do not silently reschedule or reopen.

**Acceptance cases (NotRun):**

- B101-10-A: Two contenders show close-winning writer abort without adding journal.
- B101-10-B: Approved new open-period correction preserves historical original.


## Batch 104 readiness rider: Append period lifecycle transitions

[Review scope](../../../../../review/BATCH-104-REPORT-PUBLICATION-PERIOD-CLOSE.md). Existing design and scoped repository observations reconciled in this reporting and period-close packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `2d2afa96bc81e0bc0dd7dd28d484d383a4c75fe3`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Accounting owns close decision; Ledger Services and store enforce fence.

**Typed input and preconditions:** BookId, CalendarRevision, PeriodId, OperationId, ExpectedGeneration, effective date, decision and prior CloseReceipt for reopen.

**Required result:** Compare-and-swap active generation and append immutable transition with owner receipt. Legacy list and field shapes stay compatible.

**Failure/no-effect boundary:** Pinned close checks then creates and reopen patches active record; do not infer historical immutability or atomicity from these routes.

**Acceptance cases (NotRun):**

- B104-09-A: Two concurrent distinct close decisions commit one active transition; loser gets StaleGeneration.
- B104-09-B: Close→reopen→reclose keeps three immutable events and one active generation.


## Batch 105 readiness rider: Preserve both effective lock and original transition history

[Review scope](../../../../../review/BATCH-105-MIGRATION-ACTIVATION-PACKET.md). Existing design and scoped repository observations reconciled in this migration and activation packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `2d2afa96bc81e0bc0dd7dd28d484d383a4c75fe3`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Accounting owns effective calendar; store preserves events.

**Typed input and preconditions:** BookScope, FiscalCalendarRevision, Cut, CloseDecisionRef, optional ReopenDecisionRef and transition order..

**Required result:** Compare effective read state and original transition lineage independently; retain distinct close/reopen events or preserve legacy snapshots explicitly as legacy.

**Failure/no-effect boundary:** Missing authoritative transition evidence blocks protected qualification without inventing history. Moving storage does not reopen a closed period.

**Acceptance cases (NotRun):**

- B105-09-A: Closed then reopened remains open with both decisions identifiable.
- B105-09-B: Two Books closing the same month remain disjoint and neither lock can be inherited.


## Batch 115 readiness rider: Preserve earning versus posting periods under correction

[Review scope](../../../../../review/BATCH-115-PAYROLL-REIMBURSEMENT-PACKET.md). Existing design and scoped repository observations reconciled in this payroll and reimbursement packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `2d2afa96bc81e0bc0dd7dd28d484d383a4c75fe3`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Accounting period authority and ledger owner

**Typed input and preconditions:** Original PayrollRunId, earning month, explicit correction posting day, expected generation and retrospective context; pinned closed month refuses posting and reopen separate..

**Required result:** Use independently approved open posting period or authorized reopen, keeping original earning period and original journal intact.

**Failure/no-effect boundary:** No silent date shift or retroactive report rewrite. Stale generation leaves no new journal.

**Acceptance cases (NotRun):**

- B115-05-A: Expected open period closes before correction commit; no effect and original remains.
- B115-05-B: Approved correction in next open period references original earning period without restating already issued report implicitly.


## Separate operating snapshot from admission lock

### Ownership

This file owns Authoritative period lifecycle projection.

### Does not own

This file does not own Rewriting journal or authorizing late writes.

### Invariants

Pinned close records a Book decision and is distinct from later reopen. A summary cut or missing backend cannot satisfy effective period-lock proof.

### Integration

~~~text
Authorized exact Book/month action
   ↓
Separate operating snapshot from admission lock
   ↓
Posting eligibility
~~~

### Scalability

Cover tenant period ranges with keys.

### Determinism

Pin state version and effective month.

### Resource safety

Require independent closing role.

### Errors

AlreadyClosed, EffectiveStateUnknown.

### Serialization

Original close or reopen receipt and guard revision.

### Testing

**Proposed; NotRun.** Backend guard confirms late post refused while frozen balances are inspectable.


## Future owner-local planned module boundary (NotRun)

Preserve the sole active source and its behavior at `rust/crates/domains/accounting/src/periods.rs`. The following exact planned facade at pinned design line 877 documents a possible future split, not a runtime migration or second active module. Its direct interfaces are calendar.rs, fiscal_year.rs, custom_period.rs, lifecycle.rs, status.rs, restrictions.rs, adjustment_periods.rs, reopening.rs, close/mod.rs, year_end/mod.rs. All child contracts are present in their owner planned directories. This facade describes metadata only; no financial, registry, security, or authority effect follows from importing the surface.

Proposed owner-local qualification (NotRun): Two period descriptors share dates but different original identifiers and revision scopes; preserve both, without closing or reopening a period.

Archived historical acceptance: - **ACC102-12 (NotRun).** Given: An open-period validation is completed before a concurrent close commits a newer period state. Expected: Protected write checks current version, declines stale request, and preserves original effective date; any adjustment needs explicit decision.

### Ownership

This file owns the `periods/mod` Accounting contract for the close or protected posting validator. Planned source: `rust/crates/domains/accounting/src/periods/mod.rs`, listed in the [pinned Accounting design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/accounting/ACCOUNTING-DESIGN.md). This source is not implemented at the pinned commit.

### Does not own

This file does not own issuance of permissions, identity, legal advice, provider durability, financial recognition, transport delivery or cryptographic primitives. It uses the owning ports and reports observed results without recreating those authorities.

### Invariants

Expose Accounting period and close policies without becoming storage transaction or regulatory authority.

Group qualification: Stale open state cannot qualify a later protected posting.

### Integration

```text
governed fiscal state and economic effective facts
   ↓
rust/crates/domains/accounting/src/periods/mod.rs
   ↓
close or protected posting validator
```

Logical roles: CalendarEdition, PeriodId, ExpectedState, OwnerDecision. These are contract roles, not existing signatures or data types at this pin.

### Scalability

No semantic limit is imposed on eligible scoped `periods` records. Use named limits on input, fan-out or in-flight work and return actual observed coverage, not a silently truncated result.

### Determinism

Pin immutable versions, authorized selection, locale or rendering profile when applicable, and a stable key order. Replay from the same allowed inputs must preserve typed results and safely report changed authority.

### Resource safety

Use Safe Rust and bounded processing with explicit cancellation. Release scoped temporary buffers, cursors, staged resources and permits after every outcome. Do not treat disposal of transient work as confirmed rollback of any durable owner side effect.

### Errors

Distinguish unavailable required evidence, invalid or unsupported input, scope mismatch and incomplete coverage. For this module, a failed condition in its invariant prevents qualification; if an owner change is uncertain, reconcile the original operation rather than infer rollback.

### Serialization

Carry CalendarEdition, PeriodId, ExpectedState, OwnerDecision with schema version, scoped stable references and actual evidence grade. Use only authorized fields. Preserve missing, redacted or unsupported values separately from explicit zero/null.

### Testing

[ACC102-12 acceptance](../ACCOUNTING-DESIGN.md) (NotRun). Cover this file’s exact invariant with qualifying and failing fixtures, checking typed result, scope/edition, and any actual owner outcome rather than a display status.


<!-- Proposed façade reconciliation; predecessor bytes preserved. -->

# Ownership

This file owns the documentary mapping of the current flat module `rust/crates/domains/accounting/src/periods.rs` to the master-planned future façade `rust/crates/domains/accounting/src/periods/mod.rs` (master `rust/crates/domains/accounting/ACCOUNTING-DESIGN.md:877`). The current flat module remains the single active implementation. Current source SHA-256: `ceb92dd2325923b93ced931ec87e5f09a20f54562e5c6e402b4aad7bc46e50f3`, predecessor design SHA-256: `39dc856d86306ab051664b8d8205bafec54ede79519b9f062fa0ecb441129ab5`. The current owner contract describes: Bind exact Book, effective date and period generation at proposal and recheck using effect boundary before commit.

The future façade is specified here in place, rather than adding a duplicate `mod.rs.md` beside active flat source. Exact master direct-child design closure: 10 of 10 paths present, inspected and hashed below. This is a proposed migration façade contract, not permission to move source or release runtime behavior.

# Does not own

This file does not own an additional implementation of the module, actual migration or authority change. Preserve the existing owner and all established cross-crate boundaries. Detailed semantics remain in the current flat contract and linked child contracts; the façade coordinates names and stable interface compatibility only.

# Invariants

- One active Rust module path for the existing family. Do not register both flat `periods.rs` and nested `mod.rs` as competing modules; code remains unchanged until the actual implementation migration has its own review and tests.
- Baseline source anchors (observed public or crate-visible declarations, not an assertion of exhaustive call-site compatibility): `vimbai_common` (L24), `period_of` (L39), `last_day_of` (L47), `closed_months` (L65), `close_period` (L91), `list_periods` (L135), `protected_period_listing` (L141), `reopen_period` (L180), `prepare_protected_change` (L236), `first_day_after` (L250), `refusal_for` (L264).
- Every required direct child is explicitly accounted for. Parent routing may only expose reviewed child interfaces and must preserve existing exported meanings and record identities. A child document's presence is not evidence of execution.

# Integration

```text
existing callers and authoritative owner inputs
    ↓
periods flat-to-planned façade mapping
    ↓
reviewed future child contracts and unchanged owner outputs
```

Exact planned direct children, under the eventual implementation directory:

- [`calendar.rs.md`](periods/calendar.rs.md) (SHA-256 `eaa788b9f55692b1a1388c312c4529cba73248e9a51c5540ed8ca52ce522e858`).
- [`fiscal_year.rs.md`](periods/fiscal_year.rs.md) (SHA-256 `2eb7328594ef46e0c65440a298a2b6aeb8b68cb08c0bcc946151bca7609e1fe0`).
- [`custom_period.rs.md`](periods/custom_period.rs.md) (SHA-256 `26769f4e557f9d4f287a63963658bb12acc2c9a3edcfc12261b61e9ea017fab3`).
- [`lifecycle.rs.md`](periods/lifecycle.rs.md) (SHA-256 `d83b5c9a4473526d7058684748d076c93df859f1819ab19dee2ae2fadc628275`).
- [`status.rs.md`](periods/status.rs.md) (SHA-256 `21fdd789cc6aa5ba38c5b9468067df732b2016e5ba729c8bb7d2083390c55f42`).
- [`restrictions.rs.md`](periods/restrictions.rs.md) (SHA-256 `02dc4b80330d4e0a1d78623a0b0473b0a844d291d9a54703684c53c70b823bff`).
- [`adjustment_periods.rs.md`](periods/adjustment_periods.rs.md) (SHA-256 `c2ccaeef733cff67d33c1daf8ee398b6bd71c54ce08f9936cf403620faf58a6f`).
- [`reopening.rs.md`](periods/reopening.rs.md) (SHA-256 `6c36114be5a2f2ba1accf3bf0889508f61b7cb033190de2746c6ec107b6d51ae`).
- [`mod.rs.md`](periods/close/mod.rs.md) (SHA-256 `ba68efccfd6a363368b256e1f6474110494555f787fced78e5062bf8720fd136`).
- [`mod.rs.md`](periods/year_end/mod.rs.md) (SHA-256 `bf26599764aba28dd9b8315bb0de96a075de315630f30c04b763ad749a195401`).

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

**Proposed EXT142-FACADE-4307 (NotRun).** Compare the pinned `vimbai_common` declaration at source line 24 and all inventoried caller-visible names against the eventual nested façade in an isolated implementation candidate. Check the module-specific behavior described above and the exact child acceptance cases independently; preserve current public paths and qualified outputs, detect missing or duplicated exports, and assert only one Rust module registration is active. Existing local test names observed: `a_date_reads_as_the_month_it_falls_in`, `closing_a_month_is_remembered_and_the_open_books_begin_the_day_after`, `the_year_turns_over_without_reading_as_december_of_the_same_year`, `closing_the_same_month_twice_is_refused_rather_than_recorded_twice`, `a_month_that_has_not_started_cannot_be_closed`, `a_period_that_is_not_a_month_is_refused_with_the_shape_to_write`, `a_close_without_a_day_is_refused`, `an_entry_dated_in_a_closed_month_is_refused_and_the_sentence_names_the_way_out`, `nothing_is_closed_until_something_is_closed`, `a_closed_month_can_be_reopened_and_then_a_late_entry_belongs_in_it`, `reopening_says_what_it_needs_and_refuses_a_month_that_was_never_closed`, `reopening_the_same_month_twice_is_refused_the_second_time` No source migration, build, or runtime acceptance was performed.
