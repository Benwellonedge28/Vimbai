# job_costing.rs design contract

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Jobs, the costs charged to them and what they leave over.

| Rule | Where it is tested |
| --- | --- |
| A new job starts with its contract as profit | `a_new_job_starts_with_its_contract_as_profit` |
| A cost moves the total of its job | `charging_a_cost_moves_the_jobs_running_total` |
| No cost can be charged to a job of another Book | `a_cost_cannot_be_charged_to_a_job_outside_the_book` |
| The jobs of a company together; the average margin is of the jobs with a contract value | `profitability_sums_the_companys_jobs` |

A margin is text with two decimal places, and null without a contract value. It was a float until 2026-12-27.

**Batch 069 implementation handoff reconciliation.** Preserve existing job and cost-entry API behavior; running cost total is not proof of movement, payroll, manufacturing completion or posting. See [operation contracts](../../../../../review/BATCH-069-OPERATION-INDEX.md) and [acceptance method](../../../../../review/BATCH-069-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Contract:** TRUST8-062 · **Owner lane:** Costing · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/costing/src/job_costing.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Bind job, authorized underlying costs and exact cut to immutable projection, separate from journal.

## Boundary and compatibility

Costing owns cost interpretation, not asset record, inventory and durable financial effect authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

JobCostSourceDuplicate cannot inflate total. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-062-A1

Same expense 8 submitted twice counts 8 once for same cut. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 113 readiness rider: Bind cost line and aggregate to one durable operation

[Review scope](../../../../../review/BATCH-113-SALE-STOCK-RECEIVABLES-PACKET.md). Existing design and scoped repository observations reconciled in this sale, stock and receivables packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `0627d423e83108d82f08dce8eb109f2b9109c6af`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Costing job effect owner

**Typed input and preconditions:** JobId, SourceCostId, OpId, ExpectedRevision, scoped exact Money; pinned adds line and updates running total..

**Required result:** Qualified path requires consistent line and aggregate in one receipt or records Unknown pending recovery; retries resolve original effect.

**Failure/no-effect boundary:** No duplicate charge or new operation after ambiguous outcome; existing helper not asserted atomic.

**Acceptance cases (NotRun):**

- B113-20-A: Exact retry contributes one cost line and one aggregate effect.
- B113-20-B: Lost reply resolves matching original receipt or remains Unknown without new charge.


## Append-only corrections for closed job cost views

### Ownership

This file owns qualified job cost revisions and replay of source corrections.

### Does not own

This file does not own reopening closed Accounting periods, material custody or posting.

### Invariants

Legacy add_cost writes a line before updating totals. Qualified cost applies one original component once, and later correction contributes only the exact delta against an active predecessor; a closed view remains frozen. Repair interrupted projection writes by deriving the resulting total from durable linked components; never add an original and its full corrected replacement together.

### Integration

~~~text
Qualified source component and correction against exact predecessor
   ↓
Append-only corrections for closed job cost views
   ↓
Profitability and Accounting intake
~~~

### Scalability

Stream stable grouped components with a cutoff, preserving closed snapshots and successive corrections.

### Determinism

Original component ID, correction revision, run ID and ordered owner receipts fix the eligible cost.

### Resource safety

Use exact Money and conditional admission; a lost response is not evidence of abort.

### Errors

PredecessorMismatch, CostAlreadyApplied, ProjectionUnresolved.

### Serialization

Source component/revision, original operation ID, job and run IDs, currency and exact delta.

### Testing

**Proposed; NotRun.** A closed USD 60 job later receives a USD 15 authorized correction. Old run remains USD 60, new view USD 75; interruption before totals refresh and retry do not yield USD 90.


---

## Candidate 110: planned canonical flat-root migration design

# Ownership

This file owns the job costing module surface contract for Costing `job_costing`. Planned target `src/job_costing/mod.rs` appears in the [pinned master](../COSTING-DESIGN.md) at source line 1075.

Future planned module rust/crates/domains/costing/src/job_costing/mod.rs represented here in the existing flat source companion; no parallel root or runtime migration. [Pinned master](../COSTING-DESIGN.md) line 1075.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants.

# Invariants

Track direct, indirect and allocated components independently; support append-only corrections after controlled close. A job settlement is calculated by the existing calculation owner, not reimplemented in the domain. Estimated, completed and independently accepted objects are distinct. Declare only these mapped child interfaces: `analysis/`, `components/`, `job_cost_accumulation.rs`, `job_cost_assignment.rs`, `job_cost_entry.rs`, `job_cost_estimate.rs`, `job_cost_object.rs`, `job_cost_register.rs`, `job_cost_revision.rs`, `job_cost_sheet.rs`, `job_cost_snapshot.rs`, `lifecycle/`. Registration does not execute work. The [current flat Rust module](job_costing.rs) must remain the only root until an atomic layout migration. Implement children under it first; activating `src/job_costing/mod.rs` alongside the flat root is invalid. Preserve all public exports and fixtures during any later move.

Reconciliation rule: The flat job-costing source remains active; planned child contracts preserve job identifier and distinguish reported work, observed costs and supplied allocation results. Exact direct child designs: `analysis/mod.rs.md`, `components/mod.rs.md`, `job_cost_accumulation.rs.md`, `job_cost_assignment.rs.md`, `job_cost_entry.rs.md`, `job_cost_estimate.rs.md`, `job_cost_object.rs.md`, `job_cost_register.rs.md`, `job_cost_revision.rs.md`, `job_cost_sheet.rs.md`, `job_cost_snapshot.rs.md`, `lifecycle/mod.rs.md`.

# Integration

```text
approved work and captured cost components
   ↓
job costing module surface
   ↓
job and service cost sheets
```

Resolve existing owner evidence without guessing and record typed result/provenance before exposing output.

# Scalability

No semantic limit is imposed on legitimate job costing module surface inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`ObjectClosed`, `IncompleteCost`, `UnsupportedMethod`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `ObjectId`, `ComponentId`, `QuantityUnit`, `SourceRevision`, `MethodRevision`, `OperationId`, `Status`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): Fixture J1 reported complete but allocation pending; twelve child contracts preserve complete work separately from allocation state.

Use [H](../COSTING-ACCEPTANCE-149.md#h) and the invariant above. Assert the exact source identity and result and verify no unintended business writes; **NotRun** for this planned module.


<!-- Proposed façade reconciliation; predecessor bytes preserved. -->

# Ownership

This file owns the documentary mapping of the current flat module `rust/crates/domains/costing/src/job_costing.rs` to the master-planned future façade `rust/crates/domains/costing/src/job_costing/mod.rs` (master `rust/crates/domains/costing/COSTING-DESIGN.md:1075`). The current flat module remains the single active implementation. Current source SHA-256: `560b921be858be22f74920f25f2ca146de7944250ff15c9236dfdf5989975593`, predecessor design SHA-256: `060caf2f4e4680d4794564f7743ed90e3ec633275185d36ebba4df300a3589d6`. The current owner contract describes: Bind job, authorized underlying costs and exact cut to immutable projection, separate from journal.

The future façade is specified here in place, rather than adding a duplicate `mod.rs.md` beside active flat source. Exact master direct-child design closure: 9 of 9 paths present, inspected and hashed below. This is a proposed migration façade contract, not permission to move source or release runtime behavior.

# Does not own

This file does not own an additional implementation of the module, actual migration or authority change. Preserve the existing owner and all established cross-crate boundaries. Detailed semantics remain in the current flat contract and linked child contracts; the façade coordinates names and stable interface compatibility only.

# Invariants

- One active Rust module path for the existing family. Do not register both flat `job_costing.rs` and nested `mod.rs` as competing modules; code remains unchanged until the actual implementation migration has its own review and tests.
- Baseline source anchors (observed public or crate-visible declarations, not an assertion of exhaustive call-site compatibility): `vimbai_cost_accounting` (L19), `create_job` (L34), `jobs` (L64), `add_cost` (L88), `profitability` (L128).
- Every required direct child is explicitly accounted for. Parent routing may only expose reviewed child interfaces and must preserve existing exported meanings and record identities. A child document's presence is not evidence of execution.

# Integration

```text
existing callers and authoritative owner inputs
    ↓
job_costing flat-to-planned façade mapping
    ↓
reviewed future child contracts and unchanged owner outputs
```

Exact planned direct children, under the eventual implementation directory:

- [`job_cost_object.rs.md`](job_costing/job_cost_object.rs.md) (SHA-256 `65455f4ed9f656d0382aa3302eb75957046fa205776d5d478f7e1a6648091470`).
- [`job_cost_register.rs.md`](job_costing/job_cost_register.rs.md) (SHA-256 `f04dcf2198b6cfc37819962f58bfb6206cae6cbc554cc8e5efb8728fc772ca02`).
- [`job_cost_sheet.rs.md`](job_costing/job_cost_sheet.rs.md) (SHA-256 `2fcd44e696ac0e7aa13e21707cbae728ff68a7b41acd39233d324bff827626ee`).
- [`job_cost_entry.rs.md`](job_costing/job_cost_entry.rs.md) (SHA-256 `ecaa9e6d88923fd7b32bdd271ec01f83f249d70e47e8e925a6586795dc89a413`).
- [`job_cost_assignment.rs.md`](job_costing/job_cost_assignment.rs.md) (SHA-256 `94be78b51bd32045f98d2c95983d05e6e3a1f1a57c2aca7a26c3872362b44b4e`).
- [`job_cost_accumulation.rs.md`](job_costing/job_cost_accumulation.rs.md) (SHA-256 `80e8859b8fff7fe453a9b53df52ea954710a5da69ebe78491ddc6c5d5550e313`).
- [`job_cost_estimate.rs.md`](job_costing/job_cost_estimate.rs.md) (SHA-256 `7f532b217f53c75c2cf262b1f6b174658c520ff2219ef2e9f31a2e85e2bdfd9a`).
- [`job_cost_revision.rs.md`](job_costing/job_cost_revision.rs.md) (SHA-256 `f791a7cdf42360b97815305c8f2a1ebee5ff05585bb1d7bda94a7b15ef867071`).
- [`job_cost_snapshot.rs.md`](job_costing/job_cost_snapshot.rs.md) (SHA-256 `c7d1e3e568e7e1e65eb7cc2fa36ad733d6fcdb617863023ef25ca56980f14479`).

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

**Proposed EXT142-FACADE-5267 (NotRun).** Compare the pinned `vimbai_cost_accounting` declaration at source line 19 and all inventoried caller-visible names against the eventual nested façade in an isolated implementation candidate. Check the module-specific behavior described above and the exact child acceptance cases independently; preserve current public paths and qualified outputs, detect missing or duplicated exports, and assert only one Rust module registration is active. Existing local test names observed: `a_new_job_starts_with_its_contract_as_profit`, `charging_a_cost_moves_the_jobs_running_total`, `a_cost_cannot_be_charged_to_a_job_outside_the_book`, `profitability_sums_the_companys_jobs` No source migration, build, or runtime acceptance was performed.
