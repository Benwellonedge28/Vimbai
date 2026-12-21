# pos.rs design contract

**Batch 071 implementation handoff reconciliation.** Retain legacy one-method POS and pending payment behavior; do not infer custody allocation, cash deposit or owner remittance from sale record. See [operation contracts](../../../../../review/BATCH-071-OPERATION-INDEX.md) and [acceptance method](../../../../../review/BATCH-071-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Contract:** TRUST6-048 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/payments/src/pos.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Capture scoped original POS observation and exact amount as reconciliation evidence without custody or movement.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

PosObservationConflict for same origin changed intent. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-048-A1

Repeat same observed event then alter amount; one observation and conflict, no transfer. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 113 readiness rider: Preserve till observation without inventing stock or posting

[Review scope](../../../../../review/BATCH-113-SALE-STOCK-RECEIVABLES-PACKET.md). Existing design and scoped repository observations reconciled in this sale, stock and receivables packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `52535a2b70d4059bdc9a0938462cbfff880f1788`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** POS observes takings and external references; Inventory, Accounting and Ledger Services own effects

**Typed input and preconditions:** BookScope, TerminalId, provider transaction ID, precise kind, exact Money, original sale ref and observed date; pinned sync label never mints journal ID and inventory reconciliation reports compatibility zero..

**Required result:** Store immutable original or reversal/return observation under same scoped idempotency key. New qualified visibility shows each independent receipt status; preserve existing raw status paths.

**Failure/no-effect boundary:** No auto-restock, no inferred ledger post, no actual refund or money transfer. Same-key changed body conflicts.

**Acceptance cases (NotRun):**

- B113-01-A: Exact takings replay for same terminal yields one observation; stock and ledger remain unchanged.
- B113-01-B: Legacy inventory reconciliation result zero does not prove a stock scan; protected view shows NotEvaluated.


## Qualification of independent split-tender legs

### Ownership

This file owns the POS record of tender observations and their evidence links, not the external effects.

### Does not own

This file does not own settlement, funds movement, stock mutation, invoice allocation or Ledger posting.

### Invariants

Keep the legacy single payment_method and payment_details response intact; pos_ingest sets pending and pos_mark_synced supplies no journal identity. A qualified split-tender projection binds each original leg to a specific evidence owner and exact amount/currency. Freeze the declared tender composition for that observation revision. A duplicate observation or provider reference may not count the same leg twice. A mixed observation cannot claim all legs settled while any leg is merely acknowledged; report each leg independently, including any unresolved difference. Separate observed cash on the till from cash custody confirmation.

### Integration

~~~text
Till observation and synthetic owner evidence
   ↓
POS tender reconciliation
   ↓
Receivables or Accounting evidence intake
~~~

### Scalability

Resume audit by Book, source terminal registration and original observation, then leg key; an incomplete page is not a fully qualified sale.

### Determinism

Same frozen observation and verified evidence revisions yield the same per-leg result regardless of delivery order; a changed amount with same original key conflicts.

### Resource safety

Use safe Rust and exact Money. Keep the legacy raw payment_details separate; the qualified record stores only necessary typed references, never raw card data.

### Errors

TenderBasisMismatch, LegEvidenceMissing and ObservationConflict do not certify the entire sale. Legacy sync remains explicitly non-posting.

### Serialization

Versioned Book and terminal scope, original observation and leg IDs, tender method, currency and exact amount, evidence revision and per-leg disposition.

### Testing

**Proposed; NotRun.** A USD 100 till record declares USD 80 card and USD 20 cash; card acknowledgement and independent cash custody evidence qualify only the latter, not USD 100 settlement. Replaying the till record adds no leg; an unrelated USD 80 receipt cannot qualify the card leg.


## Candidate 121: future owner-local module boundary (design-only; NotRun)

The live flat source `src/pos.rs` and its companion remain the sole active module. This preserves the proposed nested contract as an explicit future split, never an additional current module or runtime migration. Exact master path `rust/crates/domains/payments/PAYMENTS-DESIGN.md` line 622; direct owner-local child documentation verified: pos_context.rs, pos_registry.rs, pos_transaction.rs, pos_capabilities.rs, devices/mod.rs, terminals/mod.rs, transactions/mod.rs, batches/mod.rs, sessions/mod.rs, inventory/mod.rs, synchronisation/mod.rs, summaries/mod.rs. The migration is blocked until source, consumers and acceptance pass independently.

POS root presents device, terminal, transaction, batch, session, inventory and recorded synchronization descriptors as distinct references; transport status alone is not independent commitment or settlement.

Proposed acceptance (NotRun): Two synthetic POS entries share display amount; one has reported delivery acknowledgement while no stock evidence and the other has matched inventory reference; show separate evidence states without live terminal, stock or payment action.

Named existing case: `rust/crates/domains/payments/PAYMENTS-ACCEPTANCE-158.md#r` (NotRun).

### Ownership

This file owns the pos module surface contract for Payments `pos`. The planned target `src/pos/mod.rs` appears in the [pinned master](../PAYMENTS-DESIGN.md) at source line 622.

### Does not own

This file does not own payment authorization, instructions, capture, custody, execution, refunds or settlement as external actions; it records independently observed facts only. Accounting and Ledger Services own recognition and posting.

### Invariants

POS ingest, sync accepted, payment evidence, stock acceptance and posting are not the same. Never mint a journal ID, count inventory by assumed movement, or treat unknown terminal state as proof of authority. Replay scoped transaction once. Expose declared child interfaces: `batches/`, `devices/`, `inventory/`, `pos_capabilities.rs`, `pos_context.rs`, `pos_registry.rs`, `pos_transaction.rs`, `sessions/`, `summaries/`, `synchronisation/`, `terminals/`, `transactions/`. Import is inert and cannot approve or move money. Keep the [existing flat module](pos.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

### Integration

```text
qualified scoped till and offline observations
   ↓
pos module surface
   ↓
owned till evidence and independently verified consumers
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

### Scalability

No semantic limit is imposed on eligible pos module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

### Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

### Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

### Errors

Return `DuplicateConflict`, `SessionUnqualified`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

### Serialization

Version `DeviceId`, `TransactionId`, `OperationId`, `BookScope`, `SessionRef`, `Amount`, `Currency`, `SyncReceipt`, `DomainReceipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

### Testing

Apply [R](../PAYMENTS-ACCEPTANCE-158.md#r) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
