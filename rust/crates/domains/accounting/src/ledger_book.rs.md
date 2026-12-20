# ledger_book.rs design contract

**Contract:** TRUST6-034 · **Owner lane:** Accounting · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/ledger_book.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Bind accounting reads and proposals to verified tenant Book risk, chart and authority cut; no cross-Book facts mixed.

## Boundary and compatibility

Accounting owns interpretation and posting proposals. Reuse Common Money and Calculations contracts; no duplicate posting authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

LedgerBookScopeMismatch reveals no unrelated details. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-034-A1

Equal account names across Books never share statement facts or receipts. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 101 readiness rider: Book-authorized journal proposal

[Review scope](../../../../../review/BATCH-101-READINESS-DEPTH.md). Source-path identity: pinned blob `b731637df0705af6ef46e90deb17a36e310a53f0`. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Accounting interprets chart/tender/period; Ledger Services durable result remains distinct.

**Typed input and preconditions:** OriginKey, BookId, AccountMapRev, ApprovedIntent, PostingOpId, LeaseEpoch.

**Required result:** Bind query or posting preparation to the exact Book/owner scope and signed decision; any protected write uses original operation ID.

**Failure/no-effect boundary:** Do not identify an account by shared label or retain fabricated proof after mixed scope.

**Acceptance cases (NotRun):**

- B101-09-A: Same account name in two Books resolves only inside its authorized chart.
- B101-09-B: Changed intent using the same scoped posting key conflicts.


## Batch 104 readiness rider: Serialize new writes with closing

[Review scope](../../../../../review/BATCH-104-REPORT-PUBLICATION-PERIOD-CLOSE.md). Existing design and scoped repository observations reconciled in this reporting and period-close packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `b731637df0705af6ef46e90deb17a36e310a53f0`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Ledger Services owns durable commit; Accounting authorizes scope.

**Typed input and preconditions:** BookScope, JournalOpId, BusinessDate, ExpectedPeriodGeneration, optional DraftRevision, EffectDigest.

**Required result:** Atomically append journal and effect receipt and consume only matching draft; validate period generation at the fence rather than relying on preliminary refusal check.

**Failure/no-effect boundary:** Close winner or mismatched draft revision preserves original draft and returns no new effect. Unknown response must use same original ID.

**Acceptance cases (NotRun):**

- B104-12-A: Posting wins and its valid sequence is included in closed watermark.
- B104-12-B: Closing wins, then staged posting fails; original draft remains and no projection or journal was written.


## Batch 114 readiness rider: Bind vendor journal to source and selected period

[Review scope](../../../../../review/BATCH-114-PURCHASE-PAYABLES-PACKET.md). Existing design and scoped repository observations reconciled in this purchase and payables packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `b731637df0705af6ef46e90deb17a36e310a53f0`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Accounting prepares interpretation and Ledger Services owns commit

**Typed input and preconditions:** BillId, SourceRevision, exact balanced lines, period generation and OperationId; pinned validates and verifies hash-stamped entries..

**Required result:** At commit verify stable chart and period and append same-scope journal and owner receipt once; current immutable business content remains linked to source.

**Failure/no-effect boundary:** Refuse closed/stale period without moving cash/stock. Legacy hash compatibility is not authority to edit history.

**Acceptance cases (NotRun):**

- B114-03-A: P2 accepted bill produces matching one posted effect and immutable source identity.
- B114-03-B: Period closes before commit, resulting in no durable payable or linked bill effect from attempt.


## Resolve original reversal receipt after interruption

### Ownership

This file owns Protected journal reversal effect.

### Does not own

This file does not own Policy grants or rewriting journal.

### Invariants

Qualified reversal targets exact original entry and reversal intent. Keep forward entry immutable and inspect owner before any replay.

### Integration

~~~text
Approved exact original and reversal digest
   ↓
Resolve original reversal receipt after interruption
   ↓
Ledger Services and authorized readers
~~~

### Scalability

Page linked immutable entries.

### Determinism

Pin debit/credit and target versions.

### Resource safety

No fresh ID on unknown result.

### Errors

OutcomeUnknown, ReversalConflict.

### Serialization

Original entry key and reversal evidence.

### Testing

**Proposed; NotRun.** Lost original reversal reply gives same verified receipt once or stays unresolved.
