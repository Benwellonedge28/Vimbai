# subsidiary_journals.rs design contract

**Contract:** TRUST6-037 · **Owner lane:** Accounting · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/subsidiary_journals.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Trace original receipt identities to control totals at one cut; distinguish pending/rejected from qualified effects.

## Boundary and compatibility

Accounting owns interpretation and posting proposals. Reuse Common Money and Calculations contracts; no duplicate posting authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

SubsidiaryJournalCoverageGap blocks completeness. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-037-A1

Duplicate file reference counted once and missing receipt blocks reconciliation. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 114 readiness rider: Treat purchase-return compatibility signs as historical

[Review scope](../../../../../review/BATCH-114-PURCHASE-PAYABLES-PACKET.md). Existing design and scoped repository observations reconciled in this purchase and payables packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `2ec9182d9e74ad57acaba8532a9bb11b6a430ba0`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Accounting policy and ledger owner

**Typed input and preconditions:** Original BillLine and AP receipt, return disposition, exact tax/currency basis, expected open amount, period and approval. Pinned purchase return uses legacy chart/sign mapping and subsidiary balance output does not track applications..

**Required result:** Retain compatibility and original journal snapshots; protected credit applies current explicit rule and linked amount independently from physical return. Verify exact signs and owner obligations.

**Failure/no-effect boundary:** Do not infer net reduction from a legacy return label or write off obligations automatically.

**Acceptance cases (NotRun):**

- B114-08-A: Qualified USD20 vendor credit against USD100 open leaves USD80 without inferred cash movement.
- B114-08-B: Legacy purchase-return record remains as historical but cannot qualify using sign assumptions opposed to its actual recorded journal.


## Subsidiary purchase effect idempotency and exact source lineage

### Ownership

This file owns qualified subsidiary purchase recognition and repair of its projection.

### Does not own

This file does not own issuing supplier obligation evidence, moving cash or rewriting ledger lines.

### Invariants

Keep existing subledger compatibility. A qualified purchase operation joins stable accepted source fact and exact intent to Ledger Services receipt before marking posted. A changed amount or account under original identity is conflict, not new liability. Correct through separately authorized source edition and accounting reversal/amendment, retaining original relationships.

### Integration

~~~text
Accepted purchase fact and exact posting receipt
   ↓
Subsidiary purchase effect idempotency and exact source lineage
   ↓
Subsidiary ledger and reconciliation
~~~

### Scalability

Page purchases by stable owner cut with missing receipts explicitly separate from posted totals.

### Determinism

Freeze source ID, acceptance edition, authoritative posting intent and operation identity.

### Resource safety

Use exact Money and recovery read-back after interruption; do not replay a new journal to repair a failed view update.

### Errors

SourceIntentConflict, PostingReceiptMismatch, ProjectionUnresolved.

### Serialization

Scoped document/line and source evidence identities, exact intent and receipt lineage.

### Testing

**Proposed; NotRun.** Same eligible purchase twice returns one original receipt. Changing USD 20 to USD 25 under the same operation conflicts; no second liability appears.
