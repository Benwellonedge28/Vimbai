# reconciliation.rs design contract

**Contract:** TRUST9-042 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/banking/src/reconciliation.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Match exact statement and qualified ledger identity under consistent cut; keep ambiguity distinct from rejected and matched.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

BankMatchAmbiguous prevents automatic settlement. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-042-A1

Two same-amount credits with differing payer or source identity remain independent. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 112 readiness rider: Treat same-reference match as candidate not effect

[Review scope](../../../../../review/BATCH-112-IMPORT-CAPTURE-EXPORT-PACKET.md). Existing design and scoped repository observations reconciled in this import, capture and export packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `6aa6fca88271b16542739d3ea534923577620daa`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Banking attachment/reconciliation owner and Accounting

**Typed input and preconditions:** StatementLineId, target account, actual scoped cash row, currency, cut and authoritative match info; pinned legacy uses compatible matching and tolerance..

**Required result:** Keep candidate separate from QualifiedMatch; require alignment and independent authorized reconciliation evidence.

**Failure/no-effect boundary:** Reference similarity or equal amount alone never qualifies and cannot post.

**Acceptance cases (NotRun):**

- B112-19-A: Same reference under wrong account remains advisory only.
- B112-19-B: Empty reference is not auto-matched merely by equal amount.


## Reconciliation candidate set and competing claims

### Ownership

Banking owns statement/cash candidate relationships and the authorized reconciliation result.

### Does not own

It does not own a posting, funds movement, or automatically confirm customer or supplier settlement.

### Invariants

Keep current legacy auto-match response. The qualified path records all eligible identity candidates within the same account, currency and cut before decision. If two candidates still match a single statement line after permitted identity checks, require review; never select by iteration order or amount alone. Separate candidate discovery from the decision committing both references. A statement line or cash row used in an already-qualified claim cannot be reused by a concurrent qualified match; a partial owner write is unresolved until linked records are read back.

### Integration

~~~text
Grouped statement lines and qualified cash record keys
   ↓
Banking candidate set and match-admission boundary
   ↓
Reconciliation review and owner-adjustment evidence
~~~

### Scalability

Record deterministic resumable candidate sets, scoped by Bank account and cut. An incomplete page cannot prove a singleton.

### Determinism

Pin the statement revision, cash source cutoff, account and candidate identity set. Final bindings are per original operation and each consumed row identity.

### Resource safety

Use safe Rust, authorized reads and one guarded owner decision; after partial failure keep prior history and repair via original scope/ID.

### Errors

CandidateSetIncomplete, MatchAmbiguous and RowAlreadyClaimed never assert settled or posted.

### Serialization

Carry statement line ID, candidate IDs, actual account and currency, source cut, authorization/decision ID and original-result receipt.

### Testing

**Proposed; NotRun.** Two eligible cash rows in one account share reference and exact amount: remain ambiguous. Concurrently attempting separate reconciliations of the same cash row yields at most one qualified claim. A missing page cannot turn two candidates into one.
