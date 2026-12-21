# general_ledger_http.rs design contract

**Contract:** TRUST8-020 · **Owner lane:** API server · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/general_ledger_http.rs). Pinned source sampled (06e932a41b5179af90c45770123f63a3fa13ddf9). Opening lines sampled from the pinned API source or test. Coverage and behavior below are proposed, not runtime claims.

## Owned behavior

Verify exact cut, amounts and tenant isolation independently through projection and counts.

## Boundary and compatibility

The API enforces public versus protected routing and delegates current identity, scope, effect and storage decisions to the owning components. Acceptance means route behavior, not production verification. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

LedgerProjectionHttpRegression exposes foreign row or unsupported amount. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-020-A1

Two scopes same name; only selected Book rows and exact decimals. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 110 readiness rider: Read restored report at matching explicit cut

[Review scope](../../../../review/BATCH-110-BACKUP-RECOVERY-PACKET.md). Existing design and scoped repository observations reconciled in this backup and recovery packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `06e932a41b5179af90c45770123f63a3fa13ddf9`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Accounting readback qualification

**Typed input and preconditions:** Pinned in-memory report fixture uses multiple accounts/movements; protected isolated store fixture includes exact source cut and expected totals..

**Required result:** Confirm scoped original account/order/movement identities and exact amounts from named restored backend.

**Failure/no-effect boundary:** Matching report totals or account count alone cannot activate Book.

**Acceptance cases (NotRun):**

- B110-24-A: Qualified readback preserves full scoped window and exact totals.
- B110-24-B: Missing movement with same account count fails parity and leaves candidate unqualified.


## General Ledger evidence regression fixture

### Ownership

This file owns isolated general ledger outcome verification and compatibility. Retain the existing compatibility behavior at pinned source line 137.

### Does not own

This file does not own production owner behavior, external actions, rollout readiness or authorization.

### Invariants

Read ledger window shows exact cut and excludes saved drafts without reclassifying them as invalid.

### Integration

~~~text
Pinned synthetic local owner and exact requested fixture scope
   ↓
General Ledger evidence regression fixture
   ↓
Independent UI or endpoint regression evidence
~~~

### Scalability

Bound fixtures and preserve distinct evidence across configured batch sizes; no business semantic cardinality limit.

### Determinism

Freeze synthetic owner, exact input order, identity and checkpoint.

### Resource safety

Use local fixture-only substitutes and release handles; never write production or contact external destinations.

### Errors

Keep missing, rejected, partial, externally unobserved and successful states distinct.

### Serialization

Record exact typed inputs, declared basis, compatibility and expected versus observed results.

### Testing

**Proposed; NotRun.** One posted entry and one draft in same requested month; result includes one durable row and exact cutoff, draft unchanged.
