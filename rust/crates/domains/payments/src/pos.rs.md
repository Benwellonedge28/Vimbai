# pos.rs design contract

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The tills a Book runs, and the takings they report. Amounts are sent as text, such as `"150.50"`.

| Rule | Where it is tested |
| --- | --- |
| A taking keeps the places of the Book's money: three for Kuwaiti dinars, none for yen. Until 2026-12-27 it was always two | `a_till_keeps_every_place_of_its_money` in `rust/apps/api-server/tests/money_of_the_book_http.rs` |
| Square and Stripe report in the smallest unit, which is a cent for a dollar and a whole yen for a yen. Until 2026-12-27 it was always divided by a hundred | `a_report_in_whole_yen_is_not_divided_by_a_hundred`, same file |
| A report in another money than the Book's is refused | Same test |
| Stripe counts Icelandic and Ugandan money in hundredths, and ariary whole | No test of its own yet |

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


<!-- Proposed façade reconciliation; predecessor bytes preserved. -->

# Ownership

This file owns the documentary mapping of the current flat module `rust/crates/domains/payments/src/pos.rs` to the master-planned future façade `rust/crates/domains/payments/src/pos/mod.rs` (master `rust/crates/domains/payments/PAYMENTS-DESIGN.md:622`). The current flat module remains the single active implementation. Current source SHA-256: `7e0de6067a08b628dd10d3c5d222080ee1a9aad2f93ddfd9826e3f2378738fab`, predecessor design SHA-256: `91d5756c3844a0d68f96debf44031d373eea944c412384394b0aa5b7c06b8370`. The current owner contract describes: Capture scoped original POS observation and exact amount as reconciliation evidence without custody or movement.

The future façade is specified here in place, rather than adding a duplicate `mod.rs.md` beside active flat source. Exact master direct-child design closure: 4 of 4 paths present, inspected and hashed below. This is a proposed migration façade contract, not permission to move source or release runtime behavior.

# Does not own

This file does not own an additional implementation of the module, actual migration or authority change. Preserve the existing owner and all established cross-crate boundaries. Detailed semantics remain in the current flat contract and linked child contracts; the façade coordinates names and stable interface compatibility only.

# Invariants

- One active Rust module path for the existing family. Do not register both flat `pos.rs` and nested `mod.rs` as competing modules; code remains unchanged until the actual implementation migration has its own review and tests.
- Baseline source anchors (observed public or crate-visible declarations, not an assertion of exhaustive call-site compatibility): `DEVICE` (L34), `TAKING` (L36), `DEVICE_STATES` (L39), `TAKING_KINDS` (L41), `PAYMENT_METHODS` (L43), `SYNC_STATES` (L45), `pos_register_device` (L100), `pos_devices` (L139), `pos_device` (L163), `pos_set_status` (L175), `pos_ingest` (L224), `pos_batch` (L267), `pos_transactions` (L294), `pos_transaction` (L340), `pos_mark_synced` (L353), `pos_inventory_sync` (L387), `pos_reconcile_inventory` (L405), `pos_sales_summary` (L419), `pos_webhook` (L498), `pos_metrics` (L569).
- Every required direct child is explicitly accounted for. Parent routing may only expose reviewed child interfaces and must preserve existing exported meanings and record identities. A child document's presence is not evidence of execution.

# Integration

```text
existing callers and authoritative owner inputs
    ↓
pos flat-to-planned façade mapping
    ↓
reviewed future child contracts and unchanged owner outputs
```

Exact planned direct children, under the eventual implementation directory:

- [`pos_context.rs.md`](pos/pos_context.rs.md) (SHA-256 `a49c72c5feebbc1b0093e3508b20010e4776d75faefbff10faf48583fea417b4`).
- [`pos_registry.rs.md`](pos/pos_registry.rs.md) (SHA-256 `1a4c070cbe0538d48b6fe12c507f112c1e83802f95820c5bdb2cac5c79447ea7`).
- [`pos_transaction.rs.md`](pos/pos_transaction.rs.md) (SHA-256 `3f869035377dc8f8eaba8fc968abec2912b5ced297a10337608ce2c0c718b31a`).
- [`pos_capabilities.rs.md`](pos/pos_capabilities.rs.md) (SHA-256 `d62fd36e506481c9bd5db92c42c03af5d7c34ec075be64f045d01b338711e227`).

# Scalability

No semantic limit is imposed on valid module records or calls by this façade mapping. Existing observed physical budgets remain compatibility evidence rather than new semantic requirements; configurable work budgets, checked arithmetic and explicit incompleteness must preserve the module-specific child semantics.

# Determinism

Pin the existing source and contract revision, child digest set, caller inputs and owner outcome evidence before comparing a future façade. Maintain stable interface names and exact scoped operation identities; no arrival-order tie-break or silent default may change an existing meaning.

# Resource safety

Use only Safe Rust for future implementation. Keep the current module and linked owned child contracts unchanged during this documentary handoff. No active refactor, source move, backend change, external effect or operations are part of this specification. Run a separate dependency/build and resource-safety review before switching any module registration.

# Errors

Report missing child, unresolved existing export, changed signature, ambiguous route, conflicting owner or unavailable qualification separately. Do not treat a missing implementation or incomplete test as success. Keep the existing path selected if any future migration prerequisite remains unresolved.

# Serialization

The documentary façade mapping binds `current_source_path`, `source_sha256`, `planned_facade_path`, exact direct-child path/digest records, and versioned compatibility evidence. The future implementation must maintain existing wire/data representations until an explicitly reviewed versioned transition; no schema change is implied by moving declarations.

# Testing

**Proposed EXT142-FACADE-8840 (NotRun).** Compare the pinned `DEVICE` declaration at source line 34 and all inventoried caller-visible names against the eventual nested façade in an isolated implementation candidate. Check the module-specific behavior described above and the exact child acceptance cases independently; preserve current public paths and qualified outputs, detect missing or duplicated exports, and assert only one Rust module registration is active. Existing local test names observed: `a_till_is_registered_offline_and_only_once`, `a_device_state_nobody_agreed_on_is_stored_as_given`, `a_replayed_taking_cannot_double_the_takings`, `the_summary_adds_the_takings_up_and_nets_the_refunds_and_voids`, `the_three_outside_systems_are_read_in_their_own_units`, `inventory_reconciles_to_nothing_found_because_it_compares_nothing` No source migration, build, or runtime acceptance was performed.
