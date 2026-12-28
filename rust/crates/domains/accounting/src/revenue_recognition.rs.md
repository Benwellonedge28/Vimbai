# revenue_recognition.rs design contract

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Income taken into the books over the life of a contract.

| Rule | Where it is tested |
| --- | --- |
| The summary adds up every contract | Not tested in this file; the reading itself is tested in the database part |

**Batch 067 implementation handoff reconciliation.** Retain legacy omitted-amount and allocation semantics; don't call recognition on receipt, application or refund unless separately authorized earned-performance evidence qualifies. See [operation contracts](../../../../../review/BATCH-067-OPERATION-INDEX.md) and [acceptance method](../../../../../review/BATCH-067-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Contract:** TRUST7-051 · **Owner lane:** Accounting · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/revenue_recognition.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Bind exact obligations, satisfaction, prior receipts and qualified policy; propose eligible delta only.

## Boundary and compatibility

Accounting owns interpretation and posting proposals. Reuse Common Money and Calculations contracts; no duplicate posting authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

RecognitionEvidenceIncomplete blocks proposal. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-051-A1

Billing alone without satisfaction cannot authorize revenue recognition. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Recognition against enduring obligation identity

### Ownership

This file owns earned increment qualification and durable evidence for a specific obligation revision.

### Does not own

This file does not own contract acceptance authority or defining a ledger receipt.

### Invariants

Legacy recognise_revenue addresses obligations by list index and posts before updating the contract record. Qualified route uses stable obligation identity with source edition and authorized evidence. Migration maps old index only within the exact old revision. Derive incremental earned amount and repair interrupted projections from the original verified receipt, never by reissuing.

### Integration

~~~text
Qualified contract-obligation change and original posting evidence
   ↓
Recognition against enduring obligation identity
   ↓
Recognized revenue views and close
~~~

### Scalability

Page scoped milestones and amounts including disallowed increments; no schedule-size semantic cap.

### Determinism

Freeze source identity, evidence revision and cumulative earned cut; reordering rows cannot change the target.

### Resource safety

Use exact Money and owner-authorized cap checks; treat partial state as unresolved.

### Errors

ObligationMappingMissing, RecognitionConflict, EffectUnknown.

### Serialization

Contract/obligation/revision, original operation, earned increment and receipt lineage.

### Testing

**Proposed; NotRun.** Post a USD 20 increment for obligation X then lose reply before view update. Reorder contract rows; recovery still updates X once, never the former index's new occupant.


## Candidate 121: future owner-local module boundary (design-only; NotRun)

The live flat source `src/revenue_recognition.rs` and its companion remain the sole active module. This preserves the proposed nested contract as an explicit future split, never an additional current module or runtime migration. Exact master path `rust/crates/domains/accounting/ACCOUNTING-DESIGN.md` line 953; direct owner-local child documentation verified: contract.rs, contract_combination.rs, performance_obligation.rs, transaction_price.rs, variable_consideration.rs, allocation.rs, recognition/mod.rs, contract_balances/mod.rs, modifications.rs, refunds.rs, warranties.rs, principal_agent.rs, posting.rs, disclosures.rs. The migration is blocked until source, consumers and acceptance pass independently.

Revenue-recognition root exposes source agreement edition, documented obligation, supplied treatment classification and independent recognized-effect receipt references. No report or price label qualifies a new journal.

Proposed acceptance (NotRun): Synthetic obligations O1 and O2 have equal prices; O1 has supplied performance evidence and O2 only proposed edition. Reader returns distinct references and coverage grades without posting.

Named existing case: `ACC103-03` (NotRun).

### Ownership

This file owns the `revenue_recognition/mod` Accounting contract for the revenue treatment and Ledger Services. Planned source: `rust/crates/domains/accounting/src/revenue_recognition/mod.rs`, listed in the [pinned Accounting design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/accounting/ACCOUNTING-DESIGN.md). This source is not implemented at the pinned commit.

### Does not own

This file does not own issuance of permissions, identity, legal advice, provider durability, financial recognition, transport delivery or cryptographic primitives. It uses the owning ports and reports observed results without recreating those authorities.

### Invariants

Expose controlled recognition from typed contract facts and delegate durable posting.

Group qualification: Recognize only sourced exact earned increment.

### Integration

```text
approved contract and verified performance facts
   ↓
rust/crates/domains/accounting/src/revenue_recognition/mod.rs
   ↓
revenue treatment and Ledger Services
```

Logical roles: ContractEdition, ObligationId, RecognizedDelta, Operation, Receipt. These are contract roles, not existing signatures or data types at this pin.

### Scalability

No semantic limit is imposed on eligible scoped `revenue_recognition` records. Use named limits on input, fan-out or in-flight work and return actual observed coverage, not a silently truncated result.

### Determinism

Pin immutable versions, authorized selection, locale or rendering profile when applicable, and a stable key order. Replay from the same allowed inputs must preserve typed results and safely report changed authority.

### Resource safety

Use Safe Rust and bounded processing with explicit cancellation. Release scoped temporary buffers, cursors, staged resources and permits after every outcome. Do not treat disposal of transient work as confirmed rollback of any durable owner side effect.

### Errors

Distinguish unavailable required evidence, invalid or unsupported input, scope mismatch and incomplete coverage. For this module, a failed condition in its invariant prevents qualification; if an owner change is uncertain, reconcile the original operation rather than infer rollback.

### Serialization

Carry ContractEdition, ObligationId, RecognizedDelta, Operation, Receipt with schema version, scoped stable references and actual evidence grade. Use only authorized fields. Preserve missing, redacted or unsupported values separately from explicit zero/null.

### Testing

[ACC103-03 acceptance](../ACCOUNTING-DESIGN.md) (NotRun). Cover this file’s exact invariant with qualifying and failing fixtures, checking typed result, scope/edition, and any actual owner outcome rather than a display status.


<!-- Proposed façade reconciliation; predecessor bytes preserved. -->

# Ownership

This file owns the documentary mapping of the current flat module `rust/crates/domains/accounting/src/revenue_recognition.rs` to the master-planned future façade `rust/crates/domains/accounting/src/revenue_recognition/mod.rs` (master `rust/crates/domains/accounting/ACCOUNTING-DESIGN.md:953`). The current flat module remains the single active implementation. Current source SHA-256: `fbea251b66c03ce15a951800f72fc4e2751f93cd186ce84e2b8448efc5d56e91`, predecessor design SHA-256: `32b06b4716525235ae5836a8b6d686364e23e6d3dcd4e2970f5a50cf1c280c91`. The current owner contract describes: Bind exact obligations, satisfaction, prior receipts and qualified policy; propose eligible delta only.

The future façade is specified here in place, rather than adding a duplicate `mod.rs.md` beside active flat source. Exact master direct-child design closure: 14 of 14 paths present, inspected and hashed below. This is a proposed migration façade contract, not permission to move source or release runtime behavior.

# Does not own

This file does not own an additional implementation of the module, actual migration or authority change. Preserve the existing owner and all established cross-crate boundaries. Detailed semantics remain in the current flat contract and linked child contracts; the façade coordinates names and stable interface compatibility only.

# Invariants

- One active Rust module path for the existing family. Do not register both flat `revenue_recognition.rs` and nested `mod.rs` as competing modules; code remains unchanged until the actual implementation migration has its own review and tests.
- Baseline source anchors (observed public or crate-visible declarations, not an assertion of exhaustive call-site compatibility): `Obligation` (L49), `allocate_price` (L93), `recognise` (L109), `create_contract` (L145), `recognise_revenue` (L195), `list_contracts` (L314), `revenue_summary` (L332), `required_amount` (L360), `scope` (L371), `money` (L375), `contract_of` (L380), `entry_lines` (L402).
- Every required direct child is explicitly accounted for. Parent routing may only expose reviewed child interfaces and must preserve existing exported meanings and record identities. A child document's presence is not evidence of execution.

# Integration

```text
existing callers and authoritative owner inputs
    ↓
revenue_recognition flat-to-planned façade mapping
    ↓
reviewed future child contracts and unchanged owner outputs
```

Exact planned direct children, under the eventual implementation directory:

- [`contract.rs.md`](revenue_recognition/contract.rs.md) (SHA-256 `56bdb222bec9b75800ffc8fb3d87413dacb9b26aae3cc89c8ca398aab6a2fa9f`).
- [`contract_combination.rs.md`](revenue_recognition/contract_combination.rs.md) (SHA-256 `ec6ae73cff0b170b1c9532efc38a4144cb245a1f54a8fbb4212ad83204a195af`).
- [`performance_obligation.rs.md`](revenue_recognition/performance_obligation.rs.md) (SHA-256 `5744861c684af2b3eaf93d7efdc4778846fbbf7af2d7c0251aaa3aeb2f17986c`).
- [`transaction_price.rs.md`](revenue_recognition/transaction_price.rs.md) (SHA-256 `2f06bf2853ea8745cd588a184bf4cace9f149ff84e6f4a569171c8585e558ba9`).
- [`variable_consideration.rs.md`](revenue_recognition/variable_consideration.rs.md) (SHA-256 `11ebcd75686af33a05796c2febba21fa027abe4194cd3eaf3486b9dfab3a479c`).
- [`allocation.rs.md`](revenue_recognition/allocation.rs.md) (SHA-256 `bde19b98adc6cdc5a03be5889d4a6d18e602f23c1bccf28e0af45d50fe97c4ef`).
- [`mod.rs.md`](revenue_recognition/recognition/mod.rs.md) (SHA-256 `58596d9ddfc614dc50c5fa085d4df5cc8a1caf941bb14d8c2847c54d89c56faa`).
- [`mod.rs.md`](revenue_recognition/contract_balances/mod.rs.md) (SHA-256 `88edd26c47e6e003b5c718d8af73743c1e2a3bf3152abd2935863416fdf7d0cd`).
- [`modifications.rs.md`](revenue_recognition/modifications.rs.md) (SHA-256 `a7ece2c681fded88cac4d1ca92e0b2120d3a045e653cd58ab54ed339f001ce2f`).
- [`refunds.rs.md`](revenue_recognition/refunds.rs.md) (SHA-256 `52774839e57ed5793298c2826dee295ef9d70211c5005ea8d1eecdce48c7df95`).
- [`warranties.rs.md`](revenue_recognition/warranties.rs.md) (SHA-256 `c241f6ad4258e5401409467d746c0b3f7e66e1ca7ea738c1fc9731d8c2ffb8e9`).
- [`principal_agent.rs.md`](revenue_recognition/principal_agent.rs.md) (SHA-256 `e49cf7bb1cec577f8c0d71d39f99260d6b7b437d1947f9b638fb530f03d44325`).
- [`posting.rs.md`](revenue_recognition/posting.rs.md) (SHA-256 `870270bdbaa87f69dfd54050dcd00fc1510f7553d5cca23e2b90a77606c3cc7c`).
- [`disclosures.rs.md`](revenue_recognition/disclosures.rs.md) (SHA-256 `ad1cd35901b9aa24e6681d6aeae9788508b9389397347ce4df79042f0f397f4e`).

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

**Proposed EXT142-FACADE-4313 (NotRun).** Compare the pinned `Obligation` declaration at source line 49 and all inventoried caller-visible names against the eventual nested façade in an isolated implementation candidate. Check the module-specific behavior described above and the exact child acceptance cases independently; preserve current public paths and qualified outputs, detect missing or duplicated exports, and assert only one Rust module registration is active. Existing local test names observed: `allocation_splits_the_price_by_relative_standalone_value`, `an_obligation_without_a_standalone_price_keeps_the_price_it_was_given`, `recognition_stops_at_what_the_obligation_is_worth`, `a_call_with_no_amount_recognises_the_obligation_in_full`, `creating_a_contract_records_its_price_and_what_is_deferred`, `recognising_writes_the_contract_back_with_what_is_left_deferred`, `a_contract_past_double_size_keeps_every_digit`, `an_obligation_that_does_not_exist_is_refused`, `recognised_revenue_moves_from_the_customer_to_sales`, `only_what_was_earned_now_is_posted`, `the_same_recognition_twice_is_refused_rather_than_counted_twice`, `a_recognition_dated_in_a_closed_month_is_refused_in_words`, `a_book_with_nowhere_to_put_the_debt_says_so`, `the_day_can_be_said_and_is_the_day_the_entry_carries` No source migration, build, or runtime acceptance was performed.
