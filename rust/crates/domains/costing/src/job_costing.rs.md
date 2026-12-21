# job_costing.rs design contract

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
