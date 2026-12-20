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
