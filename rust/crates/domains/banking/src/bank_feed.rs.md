# bank_feed.rs design contract

**Batch 072 implementation handoff reconciliation.** Retain per-connection duplicate behavior and placeholder balance compatibility; quarantine changed native rows in the new typed pilot. See [operation contracts](../../../../../review/BATCH-072-OPERATION-INDEX.md) and [acceptance method](../../../../../review/BATCH-072-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Contract:** TRUST9-038 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/banking/src/bank_feed.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Adopt provider-signed or otherwise qualified source observations under stable account, Book, event ID and original digest; never post from ingestion alone.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

BankFeedDigestConflict preserves first admitted observation and blocks changed replay. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-038-A1

Exact original replay accepted once; changed amount under same ID gets conflict. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 112 readiness rider: Keep imported observations and statements incomplete when appropriate

[Review scope](../../../../../review/BATCH-112-IMPORT-CAPTURE-EXPORT-PACKET.md). Existing design and scoped repository observations reconciled in this import, capture and export packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `d65bf5fb2b7a37bfc27dc43a9179c220147292fe`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Banking inbox and feed parser

**Typed input and preconditions:** ConnectionId, ExternalObservationId, input digest, statement cut and parse manifest; pinned dedupes per connection and legacy MT940 closes rows at a supplied formatting marker..

**Required result:** Keep imported observations and duplicate classification separate from parse completeness/reconciliation. Require versioned source rules before certified statement coverage.

**Failure/no-effect boundary:** Fallback balance and cleared legacy state do not prove settled or posted. Unfinished input is not verified empty.

**Acceptance cases (NotRun):**

- B112-17-A: Same ID on two independent connections remains distinct; exact retry in original does not duplicate.
- B112-17-B: Truncated synthetic statement under declared grammar yields Incomplete rather than verified zero rows.


## Statement row identity and resumable page coverage

### Ownership

This file owns imported observation identity and complete statement-window coverage.

### Does not own

This file does not own confirming settlement, applying balances or creating journals.

### Invariants

Keep the legacy batch and feed observations. Qualified import binds a statement edition and connection scope to each provider/source row identity, not the amount, display reference or row text. Identical-looking rows with different IDs are distinct. Track source pages separately; lost response or incomplete continuation never means repeat of accepted rows or full statement coverage.

### Integration

~~~text
Authorized feed window, page and unique provider row
   ↓
Statement row identity and resumable page coverage
   ↓
Banking reconciliation and exact observation readers
~~~

### Scalability

Page by scoped source token and frozen edition; support many rows without loss or accidental dedupe.

### Determinism

Same origin ID and payload resumes one result; same ID with changed details is a conflict.

### Resource safety

Revalidate scope before resumption and never infer settlement or posting from feed status.

### Errors

RowIdentityConflict, StatementContinuationMissing, FeedScopeChanged.

### Serialization

Connection/feed edition, source row and batch identities, exact Money and source coverage.

### Testing

**Proposed; NotRun.** Two indistinguishable USD 20 rows with distinct provider IDs both survive. Replaying the page adds zero; missing final page leaves statement incomplete.
