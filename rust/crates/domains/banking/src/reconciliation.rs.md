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


---

## Candidate 106: planned canonical flat-root migration design

# Ownership

This file owns the reconciliation module surface contract for Banking `reconciliation`. The planned target `src/reconciliation/mod.rs` appears in the [pinned master](../BANKING-DESIGN.md) at source line 1415.

The future planned module rust/crates/domains/banking/src/reconciliation/mod.rs is represented here in the existing source companion; no parallel root is introduced. Exact pinned master [placement](../BANKING-DESIGN.md) line 1415.

# Does not own

This file does not own custody, payment initiation, funds transfers, financial instruments execution, Accounting recognition, posting or external settlement. It records qualified bank observations only.

# Invariants

Require compatible tenant/account/currency, direction and semantics before scoring. Equal top candidates stay ambiguous. One-to-many or many-to-many groups must reconcile exact signed totals and prevent double allocation. Residuals stay explicit; do not post from a weak match. Expose declared child interfaces: `bank_reconciliation.rs`, `completion/`, `differences/`, `execution/`, `history/`, `preparation/`, `reconciliation_context.rs`, `reconciliation_definition.rs`, `reconciliation_period.rs`, `reconciliation_policy.rs`, `reconciliation_result.rs`, `reconciliation_scope.rs`, `reconciliation_snapshot.rs`, `reconciliation_status.rs`. Import is inert and cannot approve or move money. Keep the [existing flat module](reconciliation.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

Reconciliation rule: Future migration is source-compatible and atomic: until one implementation-root replacement is explicitly reviewed, the existing flat source remains authoritative, and the child contracts are inert design-only. Preserve existing public import names and legacy responses; do not infer journal posting from reconciliation labels. Direct child designs (not source): [bank_reconciliation.rs.md](reconciliation/bank_reconciliation.rs.md), [mod.rs.md](reconciliation/completion/mod.rs.md), [mod.rs.md](reconciliation/differences/mod.rs.md), [mod.rs.md](reconciliation/execution/mod.rs.md), [mod.rs.md](reconciliation/history/mod.rs.md), [mod.rs.md](reconciliation/preparation/mod.rs.md), [reconciliation_context.rs.md](reconciliation/reconciliation_context.rs.md), [reconciliation_definition.rs.md](reconciliation/reconciliation_definition.rs.md), [reconciliation_period.rs.md](reconciliation/reconciliation_period.rs.md), [reconciliation_policy.rs.md](reconciliation/reconciliation_policy.rs.md), [reconciliation_result.rs.md](reconciliation/reconciliation_result.rs.md), [reconciliation_scope.rs.md](reconciliation/reconciliation_scope.rs.md), [reconciliation_snapshot.rs.md](reconciliation/reconciliation_snapshot.rs.md), [reconciliation_status.rs.md](reconciliation/reconciliation_status.rs.md).

# Integration

```text
qualified statements, book entries and approved match policy
   ↓
reconciliation module surface
   ↓
reconciliation decisions and exceptions
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible reconciliation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MatchAmbiguous`, `ResidualUnresolved`, `SourceUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `CandidateId`, `StatementRowId`, `BookEntryId`, `AccountRef`, `Currency`, `ExactAmount`, `MatchEdition`, `OriginalSource`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Synthetic read-side fixture: a stated bank line USD10 links to two same-valued candidate records. Existing compatibility path and future facade both report ambiguity, preserving original IDs and emitting no ledger or payment effects; compare public import names and legacy response shape before any actual migration.


Apply [D](../BANKING-ACCEPTANCE-157.md#d) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
