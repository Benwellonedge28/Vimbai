# protected_period.rs design contract

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Closing and opening a period of a protected Book.

| Rule | Where it is tested |
| --- | --- |
| The period is a whole month or two days, as `period_days` in `vimbai_common::dates` reads it | `a_period_has_one_name` in `rust/crates/common/src/dates.rs` |

**Batch 061 implementation handoff reconciliation.** Trace period transition and append proof on the actual backend; require explicit classification of races, unknown outcomes and stale epochs. See [operation contracts](../../../../../review/BATCH-061-OPERATION-INDEX.md) and [acceptance method](../../../../../review/BATCH-061-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Contract:** TRUST7-018 · **Owner lane:** Database adapter · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/src/protected_period.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Apply only approved governed period plan with expected generation and exact journal frontier.

## Boundary and compatibility

The adapter enforces approved scoped persistence and conditional barriers. It cannot mint authority, decide accounting policy, or author a financial effect independently. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

PeriodAuthorityChanged refuses stale closure proof. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-018-A1

Close races posting; recorded frontier accounts for qualified disposition rather than omitting accepted work. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 104 readiness rider: Extend existing period evidence with cut and generation

[Review scope](../../../../../review/BATCH-104-REPORT-PUBLICATION-PERIOD-CLOSE.md). Existing design and scoped repository observations reconciled in this reporting and period-close packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `b4b5ac7f2c41b29e3ce72880fc5b771a7c618f6a`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Database adapter persists protected evidence; period authority owns authorized decision.

**Typed input and preconditions:** BookScope, ExpectedGeneration, CalendarRevision, LedgerCut, qualified command digest and prior receipt for reopen.

**Required result:** Preserve current v1 canonical encoding and hashed result replay. Version typed generation and cut in the new receipt; validate scope and command on replay; commit receipt and transition with the post fence.

**Failure/no-effect boundary:** Existing mutation guards and result checksum do not prove inclusion cut. Reject scoped mismatch, stale generation or changed request. No new receipt on any rejected close.

**Acceptance cases (NotRun):**

- B104-25-A: V1 stored snapshot continues to replay through its existing decoder but without qualification not claimed by its schema.
- B104-25-B: Attempt qualified close when ledger cut advanced beyond admission: return StaleCut with no closed generation or new effect.


## Resolve a lost period-close response from original evidence

### Ownership

This file owns recovery of the stored outcome for an original close or reopen operation.

### Does not own

This file does not own a new close decision, current-period projection or accounting close eligibility.

### Invariants

The replay result verifies stored operation, scope and period, then checks current authority. Historical close evidence is not an instruction to reclose after a later reopen.

### Integration

~~~text
Original period operation identity and stored result
   ↓
Resolve a lost period-close response from original evidence
   ↓
Close and reopen callers
~~~

### Scalability

Return one scoped historical result without traversing all period history or opening another write transaction.

### Determinism

Use the original operation reference, operation kind and exact period; repeat response does not depend on later period transitions.

### Resource safety

After a missing post-commit reply do not initiate a fresh close; only publish the historical result to callers admitted for the replay.

### Errors

Distinguish rejection before admission from unknown after submission; reject changed result, incorrect period and unqualified current authority.

### Serialization

Store immutable operation kind, period, Book identity and original result evidence independently of current open or closed state.

### Testing

Proposed; NotRun. After a durable close loses its reply, perform a separately authorized reopen. Original close lookup returns the earlier close outcome but the period stays open, with no new close record; a timeout before initial admission is not treated as confirmed.

Provenance: pinned owner source, line 58; original design case `rust/crates/adapters/database/DATABASE-OPERATIONS-ACCEPTANCE-108.md#DB108-05`.
