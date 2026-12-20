# state_machine.rs design contract

**Contract:** TRUST6-117 · **Owner lane:** Ledger Services · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/kernel/ledger-services/src/state_machine.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Keep explicit financial document transitions, draft creation and attributed versus authenticated actor. Append history only to accepted exact revision.

## Boundary and compatibility

Services remains consumer-independent. It supplies scoped routing, diagnostic and orchestration services without replacing the Ledger Core rules or owner receipt. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

FinancialDocumentTransitionStale or unauthorized actor yields no effect. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-117-A1

Two same-revision transitions race: one history result and no posting inferred from document status. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 101 readiness rider: Document state is not a journal effect

[Review scope](../../../../../review/BATCH-101-READINESS-DEPTH.md). Source-path identity: pinned blob `d190edff79aeff396e4b1fb5537d848d532a2e98`. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** This state machine governs document lifecycle; Ledger posting authority remains independent.

**Typed input and preconditions:** DocumentId, ExpectedStateRev, RequestedTransition, CurrentGrant, EvidenceRefs.

**Required result:** Accept only declared state transition; maintain own history independently of financial result.

**Failure/no-effect boundary:** A document 'posted' or completion label cannot generate owner Ledger receipt; unexpected request rejects without state effect in protected profile.

**Acceptance cases (NotRun):**

- B101-07-A: A valid nonfinancial transition adds one history entry.
- B101-07-B: Same state text/correct amount without Ledger receipt leaves financial posting Unknown or NotRequested.


## Batch 104 readiness rider: Project close state without recreating authority

[Review scope](../../../../../review/BATCH-104-REPORT-PUBLICATION-PERIOD-CLOSE.md). Existing design and scoped repository observations reconciled in this reporting and period-close packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `d190edff79aeff396e4b1fb5537d848d532a2e98`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Ledger Services workflow projection consumes independent period receipts.

**Typed input and preconditions:** DocumentId, DocumentRevision, OwnerCloseReceipt, BookScope and authenticated ActorContext.

**Required result:** Append one durable projection per genuine receipt and revision; surface original period generation, operation and cut.

**Failure/no-effect boundary:** Reject missing or wrong-scope proofs. Workflow allowed transition and caller user field do not unlock period.

**Acceptance cases (NotRun):**

- B104-17-A: Valid document workflow transition absent period proof never closes or reopens any period.
- B104-17-B: Exact replay of independently verified close receipt produces no duplicate projection.


## Batch 110 readiness rider: Retain workflow history without inventing posting

[Review scope](../../../../../review/BATCH-110-BACKUP-RECOVERY-PACKET.md). Existing design and scoped repository observations reconciled in this backup and recovery packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `d190edff79aeff396e4b1fb5537d848d532a2e98`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Workflow projection; Ledger Services independent commit proof

**Typed input and preconditions:** DocumentId, ordered transitions, actor evidence class and optional journal receipt; pinned state machine tracks document workflow and actor fields..

**Required result:** Restore matched history in original order; qualify committed effect only against named independent receipt. Archived transition does not erase posting.

**Failure/no-effect boundary:** Do not make caller-supplied actor name authenticated or replay a posted document.

**Acceptance cases (NotRun):**

- B110-16-A: Legacy posted document without receipt remains HistoricalNotCertified.
- B110-16-B: Confirmed posted then archived retains both facts and original effect receipt.


## Revision-bound document stage transitions

### Ownership

This file owns expected-state and evidence binding of document lifecycle projection.

### Does not own

This file does not own granting actor authority, approving a new document revision or posting by status alone.

### Invariants

Legacy transition checks allowed_from and writes state/history based on supplied fields. Qualified protected transition binds prior state and exact approved document revision, current scoped decision, stable operation and owner effect receipt when target implies posting. A status update must not stand in for owner commit, and stale staged content remains unchanged.

### Integration

~~~text
Approved document edition and qualified owner decision
   ↓
Revision-bound document stage transitions
   ↓
Lifecycle and durable ledger readers
~~~

### Scalability

Keep append-only review history paged at a stable cut; checked current-state lookup is not history completeness.

### Determinism

Compare expected predecessor and exact intent revision; repeat operation recovers original transition without extending history twice.

### Resource safety

Apply guarded scoped transition; post-commit lost reply resolves receipt before any retry.

### Errors

TransitionConflict, ApprovalRevisionMismatch, PostingReceiptMissing.

### Serialization

Document/revision and predecessor IDs, original operation, scoped decision and optional durable receipt.

### Testing

**Proposed; NotRun.** Approval for USD 50 cannot advance amended USD 60 intent. After approved USD 60 posts and reply is lost, lookup returns one result; no second transition.
