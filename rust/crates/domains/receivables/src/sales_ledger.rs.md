# sales_ledger.rs design contract

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Transactions of customers, and the balances worked out from them. Every transaction of the Book is read, however many there are.

| Rule | Where it is tested |
| --- | --- |
| A balance is added up to the last transaction, also when the request follows a page cursor | `a_long_ledger_is_added_up_to_the_last_transaction` |
| The ten transactions shown are the newest ten, in the order they were written | `a_long_ledger_is_added_up_to_the_last_transaction` |
| A refund undoes a payment, is in the control account, and corrects the balances shown beside older transactions | `a_refund_undoes_a_payment_and_the_control_account_knows_of_it` |
| An amount that cannot be read gives an error that names the transaction. Other customers can still be opened | `an_unreadable_amount_gives_an_error_that_names_the_transaction` |
| A new transaction that moves what is owed has to say by how much. One that moves nothing, such as a memo, leaves the balance it is stamped with alone. Until 2026-12-27 a missing amount was zero, and a memo was stamped as if it had been added | `a_transaction_that_moves_money_says_how_much_and_one_that_does_not_changes_nothing` |

The owner decided on 2026-12-26 that a refund raises what the customer owes. This replaces the older rule in the design below that a refund takes away.


**Batch 067 implementation handoff reconciliation.** Preserve legacy replay behavior for generic debtor payment and refund DTOs; the proposed external refund of unapplied deposit does not reduce AR. See [operation contracts](../../../../../review/BATCH-067-OPERATION-INDEX.md) and [acceptance method](../../../../../review/BATCH-067-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Contract:** TRUST6-051 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/receivables/src/sales_ledger.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Project owner-qualified invoice and receipt evidence to scoped receivables view without posting.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

ReceivableEvidencePending remains unreconciled without missing effect proof. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-051-A1

Lost receipt reply leaves pending; original resolution changes view once without duplicate amount. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 113 readiness rider: Distinguish AR credit from refund of unapplied funds

[Review scope](../../../../../review/BATCH-113-SALE-STOCK-RECEIVABLES-PACKET.md). Existing design and scoped repository observations reconciled in this sale, stock and receivables packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `e08addd3177de0591d7ebdab9902380b06384c83`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Receivables interprets obligation; Payments observes external cash

**Typed input and preconditions:** MovementKind, origin event, BookScope, exact currency amount, owner application receipt; pinned legacy subtracts payments, credit notes, refunds and bad debt based on type..

**Required result:** Preserve legacy signed movements; protected typed effect joins correct obligation and separates cash observation/application.

**Failure/no-effect boundary:** A refund of unapplied funds does not alter AR and cannot trigger outgoing movement here.

**Acceptance cases (NotRun):**

- B113-12-A: Credit USD20 on AR100 leaves 80 without a cash receipt.
- B113-12-B: External refund USD10 from unused deposit has no AR effect.


## Receipt application and bounded linked reversal

### Ownership

This file owns the replay of qualified debtor application and reversal movements into outstanding balance.

### Does not own

This file does not own payment observation, refunds, Invoice issuance, Accounting recognition or authoritative Ledger posting.

### Invariants

Preserve legacy debtor_balance replay and literal movement labels. Admit a qualified movement only from the authorized application receipt bound to the specific obligation and debtor, Book and currency. A qualified reversal references the prior application and its remaining unreversed exact amount, not the receipt gross. Reversal cannot exceed that remainder across concurrent requests; an unapplied refund produces no debtor movement. If the application reply is lost, recover its original receipt rather than submit another movement.

### Integration

~~~text
Qualified application receipt and linked correction
   ↓
Sales Ledger scoped replay
   ↓
Debtor balance and reconciliation readers
~~~

### Scalability

Page immutable movements at a frozen cutoff and keep reversal linkage available even when display lists only recent movements.

### Determinism

Preserve the effective movement cut and original operation ID; stable owner ordering resolves competing reversals without inventing new balances.

### Resource safety

Use safe Rust and exact Money; request a guarded owner consume for remaining reversible value, not a read-then-write balance check.

### Errors

ApplicationUnverified, ReversalExceedsRemaining and MovementScopeMismatch leave existing qualified balances unchanged.

### Serialization

Carry obligation, debtor and Book IDs, applied/reversed exact values and currency, original application receipt, operation and effective cutoff.

### Testing

**Proposed; NotRun.** USD 100 due plus USD 30 observed stays USD 100 due until applied, then USD 70. A confirmed USD 5 reversal restores USD 75 once. Two proposed reversals for the final USD 25 cannot both be accepted.


## Candidate 120: future owner-local module boundary (design-only; NotRun)

The live flat source `src/sales_ledger.rs` and its companion remain the sole active module. This preserves the proposed nested contract as an explicit future split, never an additional current module or runtime migration. Exact master path `rust/crates/domains/receivables/RECEIVABLES-DESIGN.md` line 834; direct owner-local child documentation verified: debtor_transaction.rs, transaction_identity.rs, transaction_reference.rs, movement_definition.rs, movement_registry.rs, movements/mod.rs, balances/mod.rs, projections/mod.rs. The migration is blocked until source, consumers and acceptance pass independently.

Sales ledger reader retains original invoice, movement/reference identity and supplied committed status as distinct evidence, and does not interpret an imported receipt or staged request as proof of settlement.

Proposed acceptance (NotRun): Two synthetic invoices I1 and I2 share total; a movement record references I1, a receipt only I2. Reader reports distinct records and original links without silently matching or changing either.

Named existing case: `rust/crates/domains/receivables/RECEIVABLES-ACCEPTANCE-158.md#b` (NotRun).

### Ownership

This file owns the sales ledger module surface contract for Receivables `sales_ledger`. The planned target `src/sales_ledger/mod.rs` appears in the [pinned master](../RECEIVABLES-DESIGN.md) at source line 834.

### Does not own

This file does not own billing/issue authority, bank observations, provider settlement, Accounting recognition, Ledger posting, grants or external collection. It never moves money.

### Invariants

External receipt, approved application, balance movement and posting are independent. Conserve receipt as applied plus unapplied per currency; operations reference original allocation/credit on reversal. No duplicate application or forced cross-currency matching. Expose declared child interfaces: `balances/`, `debtor_transaction.rs`, `movement_definition.rs`, `movement_registry.rs`, `movements/`, `projections/`, `transaction_identity.rs`, `transaction_reference.rs`. Import is inert and cannot approve or move money. Keep the [existing flat module](sales_ledger.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

### Integration

```text
qualified receipts and approved allocation request
   ↓
sales ledger module surface
   ↓
receivables movement and independent Accounting intake
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

### Scalability

No semantic limit is imposed on eligible sales ledger module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

### Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

### Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

### Errors

Return `ReceiptUnverified`, `AlreadyApplied`, `AllocationExceedsBalance`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

### Serialization

Version `ReceiptId`, `OpenItemId`, `AllocationId`, `SourceParty`, `Currency`, `Applied`, `Unapplied`, `Revision`, `OwnerReceipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

### Testing

Apply [B](../RECEIVABLES-ACCEPTANCE-158.md#b) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.


<!-- Proposed façade reconciliation; predecessor bytes preserved. -->

# Ownership

This file owns the documentary mapping of the current flat module `rust/crates/domains/receivables/src/sales_ledger.rs` to the master-planned future façade `rust/crates/domains/receivables/src/sales_ledger/mod.rs` (master `rust/crates/domains/receivables/RECEIVABLES-DESIGN.md:834`). The current flat module remains the single active implementation. Current source SHA-256: `e7b76c3ff6d0e26b7f59f89839337b009aab64a3403186047af91f6025558def`, predecessor design SHA-256: `8d1a339a0476b7b77d0b09816d1f11a606ea73915c170071218c6712cb601431`. The current owner contract describes: Project owner-qualified invoice and receipt evidence to scoped receivables view without posting.

The future façade is specified here in place, rather than adding a duplicate `mod.rs.md` beside active flat source. Exact master direct-child design closure: 5 of 5 paths present, inspected and hashed below. This is a proposed migration façade contract, not permission to move source or release runtime behavior.

# Does not own

This file does not own an additional implementation of the module, actual migration or authority change. Preserve the existing owner and all established cross-crate boundaries. Detailed semantics remain in the current flat contract and linked child contracts; the façade coordinates names and stable interface compatibility only.

# Invariants

- One active Rust module path for the existing family. Do not register both flat `sales_ledger.rs` and nested `mod.rs` as competing modules; code remains unchanged until the actual implementation migration has its own review and tests.
- Baseline source anchors (observed public or crate-visible declarations, not an assertion of exhaustive call-site compatibility): `add_debtor_transaction` (L64), `control_summary` (L98), `debtor_balance` (L156), `list_debtors` (L184), `reconcile` (L197).
- Every required direct child is explicitly accounted for. Parent routing may only expose reviewed child interfaces and must preserve existing exported meanings and record identities. A child document's presence is not evidence of execution.

# Integration

```text
existing callers and authoritative owner inputs
    ↓
sales_ledger flat-to-planned façade mapping
    ↓
reviewed future child contracts and unchanged owner outputs
```

Exact planned direct children, under the eventual implementation directory:

- [`debtor_transaction.rs.md`](sales_ledger/debtor_transaction.rs.md) (SHA-256 `138f1ffec373b9c4315e970d2862a1224cbe835e23f4193d1823fe2c8f5e58dc`).
- [`transaction_identity.rs.md`](sales_ledger/transaction_identity.rs.md) (SHA-256 `1e98b4e9ef4cc54959cb51cc44fefe64f9506d02ac5dc57d69e52117048fb415`).
- [`transaction_reference.rs.md`](sales_ledger/transaction_reference.rs.md) (SHA-256 `4883de022c4376bdf61ed72c26cd79beecf611eeef8786e4790ef9145c832b87`).
- [`movement_definition.rs.md`](sales_ledger/movement_definition.rs.md) (SHA-256 `d97c171da178a693d1cf3db9017690cdd0e9650f4c39260455f8f2a32df5c7ab`).
- [`movement_registry.rs.md`](sales_ledger/movement_registry.rs.md) (SHA-256 `cf164b057dfb4d3e42a9f2835391d40a9b5f3292c05cde6a60908bd065bbf521`).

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

**Proposed EXT142-FACADE-9224 (NotRun).** Compare the pinned `add_debtor_transaction` declaration at source line 64 and all inventoried caller-visible names against the eventual nested façade in an isolated implementation candidate. Check the module-specific behavior described above and the exact child acceptance cases independently; preserve current public paths and qualified outputs, detect missing or duplicated exports, and assert only one Rust module registration is active. Existing local test names observed: `a_debtors_balance_is_the_replay_of_its_own_transactions`, `the_control_account_is_the_movements_and_its_closing_figure_agrees_with_the_replay`, `an_as_at_date_keeps_only_the_transactions_up_to_that_day`, `reconciling_compares_the_two_and_counts_a_cent_as_agreed`, `a_type_that_neither_adds_nor_takes_away_moves_nothing`, `a_transaction_is_stamped_with_the_balance_it_leaves_behind` No source migration, build, or runtime acceptance was performed.
