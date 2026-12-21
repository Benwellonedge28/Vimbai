# automation.rs design contract

**Contract:** TRUST7-069 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/reporting/src/automation.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Bind scheduled generation to approved cut and stable run ID; distinguish missed schedule from current ledger cut.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

ReportRunPending when cut not qualified. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-069-A1

After missing interval, do not substitute wall clock for historical closed cut. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 104 readiness rider: Bind each occurrence to one durable result

[Review scope](../../../../../review/BATCH-104-REPORT-PUBLICATION-PERIOD-CLOSE.md). Existing design and scoped repository observations reconciled in this reporting and period-close packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `c1843fbcebe8aa3251f59271d4ce688c00af5fed`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Reporting recurrence semantics; Runtime execution and fence; Documents materialization.

**Typed input and preconditions:** Scoped TemplateRevision, ScheduleRevision, time zone rules version, planned instant, OccurrenceId, attempt lease and digest.

**Required result:** Persist schedule against supplied scoped template and progress each admitted occurrence once. Retain exact report receipt so replay never generates duplicate publication. Report job state and delivery state separately.

**Failure/no-effect boundary:** Template or permission is missing, lease expired, schedule revision paused or stale: no new publication. Already committed artifacts remain immutable.

**Acceptance cases (NotRun):**

- B104-20-A: Following a crash after publish, same occurrence returns original artifact with no second publication or event.
- B104-20-B: Pause commits before staged worker publish: worker fails fence check without altering prior history.


## Scheduled report watermark and replay

### Ownership

This file owns qualified scheduled generation and its source-coverage frontier.

### Does not own

This file does not own publishing, source event sequencing, or ledger effects.

### Invariants

Legacy run defaults missing templates to empty sections and updates schedule last_run after report creation. Protected run pins exact template edition and required source frontier; a received event beyond a gap does not qualify the report. Replay repairs scheduler checkpoint from existing run without changing issued content.

### Integration

~~~text
Scoped schedule occurrence and owner event receipts
   ↓
Scheduled report watermark and replay
   ↓
Generated report staging and reconciliation
~~~

### Scalability

Page each required source separately and preserve holes until receipts prove continuity.

### Determinism

Use stable occurrence and pinned template/source revisions, with original-run lookup on restart.

### Resource safety

Do not dispatch during verification or turn missing inputs into qualified empty content.

### Errors

TemplateMissing, SourceCoverageGap, RunOutcomeUnknown.

### Serialization

Occurrence ID, template edition, source frontier and generated artifact ref.

### Testing

**Proposed; NotRun.** Event 7 repeats, 9 arrives before 8. Record 7 once and stop at 7; closing the gap only enables a later edition.


## Candidate 122: future owner-local module boundary (design-only; NotRun)

The live flat source `src/automation.rs` and its companion remain the sole active module. This preserves the proposed nested contract as an explicit future split, never an additional current module or runtime migration. Exact master path `rust/crates/domains/reporting/REPORTING-DESIGN.md` line 1819; direct owner-local child documentation verified: automation_context.rs, automation_definition.rs, automation_registry.rs, triggers/mod.rs, execution/mod.rs, lifecycle/mod.rs. The migration is blocked until source, consumers and acceptance pass independently.

Automation catalogue keeps context, request, trigger, run and lifecycle descriptors linked by original operation/reference ID. Reading a stored run label cannot execute, cancel or deliver a report.

Proposed acceptance (NotRun): Two hypothetical automation contexts share display title and route to distinct report editions; one run metadata says complete but lacks an artifact pointer. Reader displays context and run status separately without invoking a scheduler or transmitting a document.

Named existing case: `rust/crates/domains/reporting/REPORTING-ACCEPTANCE-155.md#h` (NotRun).

### Ownership

This file owns the automation module surface contract for Reporting `automation`. The planned target `src/automation/mod.rs` appears in the [pinned master](../REPORTING-DESIGN.md) at source line 1819.

### Does not own

This file does not own source mutations, Accounting recognition, Ledger posting, settlement, provider delivery, access grants, document engine or pure mathematics.

### Invariants

A recipient list or scheduling success is not proof of dispatch, acceptance or delivery. Recheck audience before effect. Use a stable operation and occurrence ID; uncertain outcomes resolve before retries. No real communication is performed by the package. Expose only declared child interfaces: `automation_context.rs`, `automation_definition.rs`, `automation_registry.rs`, `execution/`, `lifecycle/`, `triggers/`. Import does not render, publish, transmit or grant access. Keep the [existing flat module](automation.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

### Integration

```text
approved report edition and current scoped recipients
   ↓
automation module surface
   ↓
qualified delivery handoff and status review
```

Require qualified audience, exact owner evidence and stable edition; policy authorization, provider acknowledgments and durable outcome are separate states.

### Scalability

No semantic limit is imposed on eligible automation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

### Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

### Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

### Errors

Return `AuthorityRevoked`, `OutcomeUnknown`, `ReceiptMissing`, `ScheduleConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

### Serialization

Version `ReportId`, `Edition`, `OperationId`, `RecipientRef`, `Channel`, `PolicyEdition`, `ProviderReceipt`, `Outcome`, `ScheduleOccurrence`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

### Testing

Apply [H](../REPORTING-ACCEPTANCE-155.md#h) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.


<!-- Proposed façade reconciliation; predecessor bytes preserved. -->

# Ownership

This file owns the documentary mapping of the current flat module `rust/crates/domains/reporting/src/automation.rs` to the master-planned future façade `rust/crates/domains/reporting/src/automation/mod.rs` (master `rust/crates/domains/reporting/REPORTING-DESIGN.md:1819`). The current flat module remains the single active implementation. Current source SHA-256: `c8471272e17239c2667e411d342266500da910eac42b5c31ab820d7ad0101b32`, predecessor design SHA-256: `57227f31410ecf4db1c5575aec9b7a121c2bd73471b9cd24b3542a7150bb0f68`. The current owner contract describes: Bind scheduled generation to approved cut and stable run ID; distinguish missed schedule from current ledger cut.

The future façade is specified here in place, rather than adding a duplicate `mod.rs.md` beside active flat source. Exact master direct-child design closure: 3 of 3 paths present, inspected and hashed below. This is a proposed migration façade contract, not permission to move source or release runtime behavior.

# Does not own

This file does not own an additional implementation of the module, actual migration or authority change. Preserve the existing owner and all established cross-crate boundaries. Detailed semantics remain in the current flat contract and linked child contracts; the façade coordinates names and stable interface compatibility only.

# Invariants

- One active Rust module path for the existing family. Do not register both flat `automation.rs` and nested `mod.rs` as competing modules; code remains unchanged until the actual implementation migration has its own review and tests.
- Baseline source anchors (observed public or crate-visible declarations, not an assertion of exhaustive call-site compatibility): `create_template` (L172), `list_templates` (L207), `create_schedule` (L221), `list_schedules` (L258), `run_report` (L272), `list_generated_reports` (L329), `pause_schedule` (L347), `resume_schedule` (L362).
- Every required direct child is explicitly accounted for. Parent routing may only expose reviewed child interfaces and must preserve existing exported meanings and record identities. A child document's presence is not evidence of execution.

# Integration

```text
existing callers and authoritative owner inputs
    ↓
automation flat-to-planned façade mapping
    ↓
reviewed future child contracts and unchanged owner outputs
```

Exact planned direct children, under the eventual implementation directory:

- [`automation_context.rs.md`](automation/automation_context.rs.md) (SHA-256 `10f83f995f8dd22bcb700d6c383ca64fc37148996ccc39bded91c3bba8ac7cec`).
- [`automation_definition.rs.md`](automation/automation_definition.rs.md) (SHA-256 `8dd865a99043bdddd8f2576637330175e2dec06a4a12709442716593da3dd9f5`).
- [`automation_registry.rs.md`](automation/automation_registry.rs.md) (SHA-256 `f423bf87c940775cc53197539b4b5d144d3813a684d14e40471405f05c0f1a0e`).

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

**Proposed EXT142-FACADE-9234 (NotRun).** Compare the pinned `create_template` declaration at source line 172 and all inventoried caller-visible names against the eventual nested façade in an isolated implementation candidate. Check the module-specific behavior described above and the exact child acceptance cases independently; preserve current public paths and qualified outputs, detect missing or duplicated exports, and assert only one Rust module registration is active. Existing local test names observed: `a_template_states_one_of_four_report_types_and_nothing_else`, `a_schedule_needs_a_template_that_exists`, `a_schedule_starts_active_with_its_next_run_at_the_moment_it_was_recorded`, `running_a_schedule_copies_the_template_and_moves_the_last_run`, `a_schedule_addressing_nobody_generates_rather_than_delivers`, `a_paused_schedule_does_not_run_and_says_so`, `pausing_keeps_the_reports_the_schedule_already_produced`, `a_report_listing_keeps_the_newest_and_narrows_to_one_schedule`, `another_books_template_is_not_mine_to_schedule` No source migration, build, or runtime acceptance was performed.
