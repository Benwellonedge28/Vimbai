# bank_feed.rs design contract

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Transactions from the bank, and the rules that recognise them.

| Rule | Where it is tested |
| --- | --- |
| A rule with an amount that cannot be read, or a transaction with one, matches nothing | `a_rule_whose_band_or_a_transaction_whose_amount_cannot_be_read_matches_nothing` |
| A period holds its whole first and last day, however the caller writes them. Until 2026-12-27 dates were compared as text, and an entry of the first or last day could be left out | `a_period_holds_its_first_and_its_last_day_however_they_are_written` in `rust/crates/common/src/dates.rs` |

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


---

## Candidate 110: planned canonical flat-root migration design

# Ownership

This file owns the bank feed module surface contract for Banking `bank_feed`. The planned target `src/bank_feed/mod.rs` appears in the [pinned master](../BANKING-DESIGN.md) at source line 968.

Future planned module rust/crates/domains/banking/src/bank_feed/mod.rs represented here in the existing flat source companion; no parallel root or runtime migration. [Pinned master](../BANKING-DESIGN.md) line 968.

# Does not own

This file does not own custody, payment initiation, funds transfers, financial instruments execution, Accounting recognition, posting or external settlement. It records qualified bank observations only.

# Invariants

Keep original source bytes/reference, row occurrence, exact currency and date roles; reject malformed rows without silently accepting an incomplete statement. Deduplicate using qualified transaction identity, not matching amount/date, and preserve repeat payments with distinct IDs. Expose declared child interfaces: `bank_feed.rs`, `feed_batch.rs`, `feed_connection.rs`, `feed_cursor.rs`, `feed_definition.rs`, `feed_history.rs`, `feed_registry.rs`, `feed_status.rs`, `feed_transaction.rs`, `feed_watermark.rs`, `ingestion/`, `rules/`, `synchronisation/`, `webhooks/`. Import is inert and cannot approve or move money. Keep the [existing flat module](bank_feed.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

Reconciliation rule: The existing flat bank feed implementation remains the only executable root until a future independently qualified atomic migration. All 14 exact planned direct children are document contracts only; preserve observed source, raw and normalized rows, receipts, rule proposals and gap status independently. Exact direct child designs: `bank_feed.rs.md`, `feed_batch.rs.md`, `feed_connection.rs.md`, `feed_cursor.rs.md`, `feed_definition.rs.md`, `feed_history.rs.md`, `feed_registry.rs.md`, `feed_status.rs.md`, `feed_transaction.rs.md`, `feed_watermark.rs.md`, `ingestion/mod.rs.md`, `rules/mod.rs.md`, `synchronisation/mod.rs.md`, `webhooks/mod.rs.md`.

# Integration

```text
authorized bank-source snapshots and reviewed imports
   ↓
bank feed module surface
   ↓
versioned external observation intake
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible bank feed module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CurrencyMismatch`, `DuplicateConflict`, `IncompleteStatement`, `RowInvalid`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SourceRef`, `ImportId`, `RowId`, `AccountRef`, `ExternalRecordId`, `ExactAmount`, `Currency`, `StatementEdition`, `ValueDate`, `BookingDate`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Fixture B1 contains observed raw row, normalized candidate, receipt absent and incomplete feed gap; manifest has 14 unique planned direct children while existing caller behavior remains unchanged and no posting is inferred.

Apply [B](../BANKING-ACCEPTANCE-157.md#b) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.


<!-- Proposed façade reconciliation; predecessor bytes preserved. -->

# Ownership

This file owns the documentary mapping of the current flat module `rust/crates/domains/banking/src/bank_feed.rs` to the master-planned future façade `rust/crates/domains/banking/src/bank_feed/mod.rs` (master `rust/crates/domains/banking/BANKING-DESIGN.md:968`). The current flat module remains the single active implementation. Current source SHA-256: `e5cc4e19d71b8e8ae420ae1507ddc224706bd5aab79428572a6523525d086ba5`, predecessor design SHA-256: `39909801cc92a901adb771dee65454483a70c88d0c966297ae6c598b34b1687a`. The current owner contract describes: Adopt provider-signed or otherwise qualified source observations under stable account, Book, event ID and original digest; never post from ingestion alone.

The future façade is specified here in place, rather than adding a duplicate `mod.rs.md` beside active flat source. Exact master direct-child design closure: 10 of 10 paths present, inspected and hashed below. This is a proposed migration façade contract, not permission to move source or release runtime behavior.

# Does not own

This file does not own an additional implementation of the module, actual migration or authority change. Preserve the existing owner and all established cross-crate boundaries. Detailed semantics remain in the current flat contract and linked child contracts; the façade coordinates names and stable interface compatibility only.

# Invariants

- One active Rust module path for the existing family. Do not register both flat `bank_feed.rs` and nested `mod.rs` as competing modules; code remains unchanged until the actual implementation migration has its own review and tests.
- Baseline source anchors (observed public or crate-visible declarations, not an assertion of exhaustive call-site compatibility): `create_connection` (L88), `list_connections` (L146), `get_connection` (L160), `delete_connection` (L169), `import_transaction` (L233), `import_batch` (L278), `Mt940Line` (L320), `parse_mt940` (L346), `import_mt940` (L393), `list_feed_transactions` (L445), `get_feed_transaction` (L479), `update_transaction_status` (L490), `link_transaction` (L515), `start_sync` (L540), `sync_history` (L577), `get_sync` (L596), `account_balance` (L611), `create_feed_rule` (L636), `list_feed_rules` (L676), `update_feed_rule` (L693), `delete_feed_rule` (L748), `matched_rule` (L812), `apply_rules` (L822), `handle_webhook` (L863), `statistics` (L905).
- Every required direct child is explicitly accounted for. Parent routing may only expose reviewed child interfaces and must preserve existing exported meanings and record identities. A child document's presence is not evidence of execution.

# Integration

```text
existing callers and authoritative owner inputs
    ↓
bank_feed flat-to-planned façade mapping
    ↓
reviewed future child contracts and unchanged owner outputs
```

Exact planned direct children, under the eventual implementation directory:

- [`bank_feed.rs.md`](bank_feed/bank_feed.rs.md) (SHA-256 `d350af688814082cd364dbdb65a5a81b8369064b3ecaf02d893351dc3f23649b`).
- [`feed_definition.rs.md`](bank_feed/feed_definition.rs.md) (SHA-256 `087de2325924541e42b052b905d24a4e6f100be5c067cad47f5278f8ab37d89d`).
- [`feed_registry.rs.md`](bank_feed/feed_registry.rs.md) (SHA-256 `613c643717ad3151746356b7a946bc5700d0bbc401e906846cd6db48c3f71f17`).
- [`feed_connection.rs.md`](bank_feed/feed_connection.rs.md) (SHA-256 `9ff2880483ffdfa06bdae17ff85f97b037319cec18b90b8c145488d0394a23a1`).
- [`feed_transaction.rs.md`](bank_feed/feed_transaction.rs.md) (SHA-256 `9084f0333e3573f9a321a7b379055942aec636663980b668ec62d0f14349a7c1`).
- [`feed_batch.rs.md`](bank_feed/feed_batch.rs.md) (SHA-256 `c4bbdc17ed0fe2b30cbd53fd43cb4cc77488a4908b68ea8aa17151c7034b4bdf`).
- [`feed_cursor.rs.md`](bank_feed/feed_cursor.rs.md) (SHA-256 `fa8575fb0d786917131028d63bac37e121444de1beae1c4f039e909f647a108f`).
- [`feed_watermark.rs.md`](bank_feed/feed_watermark.rs.md) (SHA-256 `ab26e4ada12a9cf645271087a3b930c558aa8c5ac5fdc25fdb25fde9f4bda657`).
- [`feed_status.rs.md`](bank_feed/feed_status.rs.md) (SHA-256 `79d9b4ebfd8c4e40d2e4431f4dbe284243f06f6ff1850c29d590c9c685518f2e`).
- [`feed_history.rs.md`](bank_feed/feed_history.rs.md) (SHA-256 `ea80314cae1fd6921bfa890fb11e604443a2ed32651e02cb15999e170c9a2221`).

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

**Proposed EXT142-FACADE-4634 (NotRun).** Compare the pinned `create_connection` declaration at source line 88 and all inventoried caller-visible names against the eventual nested façade in an isolated implementation candidate. Check the module-specific behavior described above and the exact child acceptance cases independently; preserve current public paths and qualified outputs, detect missing or duplicated exports, and assert only one Rust module registration is active. Existing local test names observed: `a_transaction_arrives_cleared_unless_the_feed_says_pending`, `the_same_external_id_on_two_connections_is_two_transactions`, `an_amount_band_is_measured_against_the_absolute_amount`, `the_highest_priority_matching_rule_wins`, `a_rule_that_is_asleep_never_matches`, `a_transaction_with_no_merchant_still_satisfies_a_merchant_pattern`, `an_mt940_line_carries_its_date_reference_and_signed_amount`, `a_debit_in_an_mt940_statement_is_marked_as_one`, `an_mt940_transaction_is_only_closed_by_its_narrative`, `the_balance_answer_says_it_is_a_placeholder`, `a_status_the_service_does_not_know_is_refused`, `the_reconciliation_rate_is_a_percentage_of_what_arrived`, `a_webhook_for_an_unknown_provider_is_refused`, `a_webhook_that_is_not_plaid_transactions_imports_nothing` No source migration, build, or runtime acceptance was performed.
