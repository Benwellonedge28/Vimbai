# facts.rs design contract

**Contract:** TRUST6-029 · **Owner lane:** Accounting · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/facts.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Keep typed observations separate from derived assertions and require exact unit, source revision and dates in evidence.

## Boundary and compatibility

Accounting owns interpretation and posting proposals. Reuse Common Money and Calculations contracts; no duplicate posting authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

AccountingFactProvenanceMissing blocks authoritative use. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-029-A1

Balanced input without required source revision still cannot be proposed as qualified. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reject ambiguous chart account evidence

### Ownership

This file owns Scoped externally interpretable accounting fact.

### Does not own

This file does not own Granting chart authority or moving cash.

### Invariants

Exact owner chart lookup refuses zero or multiple matches. Equal amount under wrong account identity is not the same fact.

### Integration

~~~text
Approved Book-specific source
   ↓
Reject ambiguous chart account evidence
   ↓
Ledger Services and reporting
~~~

### Scalability

Page scoped candidate accounts.

### Determinism

Pin account mapping revision.

### Resource safety

No guessed choice.

### Errors

AmbiguousAccount, MissingAccount.

### Serialization

Fact, resolved owner account and original receipt.

### Testing

**Proposed; NotRun.** Configured backend refuses equal balances with wrong account IDs.


## Candidate 121: future owner-local module boundary (design-only; NotRun)

The live flat source `src/facts.rs` and its companion remain the sole active module. This preserves the proposed nested contract as an explicit future split, never an additional current module or runtime migration. Exact master path `rust/crates/domains/accounting/ACCOUNTING-DESIGN.md` line 595; direct owner-local child documentation verified: economic_event.rs, business_fact.rs, source.rs, provenance.rs, lifecycle.rs, validation.rs, classification.rs, duplicate_detection.rs, corrections.rs, types/mod.rs. The migration is blocked until source, consumers and acceptance pass independently.

Accounting fact catalogue retains distinct supplied fact kind, original scoped source and recorded evidence quality separate from posting.

Proposed acceptance (NotRun): Two fact records share amount, one a purchase observation and other accepted inventory evidence with distinct IDs; root retains separate fact types and does not post invoice.

Named existing case: `ACC102-02` (NotRun).

### Ownership

This file owns the `facts/mod` Accounting contract for the consumer-neutral recognition workflow. Planned source: `rust/crates/domains/accounting/src/facts/mod.rs`, listed in the [pinned Accounting design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/accounting/ACCOUNTING-DESIGN.md). This source is not implemented at the pinned commit.

### Does not own

This file does not own issuance of permissions, identity, legal advice, provider durability, financial recognition, transport delivery or cryptographic primitives. It uses the owning ports and reports observed results without recreating those authorities.

### Invariants

Expose reusable fact-to-accounting intent orchestration; no domain-specific source logic.

Group qualification: Business observation does not imply recognition or posting.

### Integration

```text
authorized source facts and approved treatment inputs
   ↓
rust/crates/domains/accounting/src/facts/mod.rs
   ↓
consumer-neutral recognition workflow
```

Logical roles: FactEdition, Decision, ExactValue, ReceiptRef. These are contract roles, not existing signatures or data types at this pin.

### Scalability

No semantic limit is imposed on eligible scoped `facts` records. Use named limits on input, fan-out or in-flight work and return actual observed coverage, not a silently truncated result.

### Determinism

Pin immutable versions, authorized selection, locale or rendering profile when applicable, and a stable key order. Replay from the same allowed inputs must preserve typed results and safely report changed authority.

### Resource safety

Use Safe Rust and bounded processing with explicit cancellation. Release scoped temporary buffers, cursors, staged resources and permits after every outcome. Do not treat disposal of transient work as confirmed rollback of any durable owner side effect.

### Errors

Distinguish unavailable required evidence, invalid or unsupported input, scope mismatch and incomplete coverage. For this module, a failed condition in its invariant prevents qualification; if an owner change is uncertain, reconcile the original operation rather than infer rollback.

### Serialization

Carry FactEdition, Decision, ExactValue, ReceiptRef with schema version, scoped stable references and actual evidence grade. Use only authorized fields. Preserve missing, redacted or unsupported values separately from explicit zero/null.

### Testing

[ACC102-02 acceptance](../ACCOUNTING-DESIGN.md) (NotRun). Cover this file’s exact invariant with qualifying and failing fixtures, checking typed result, scope/edition, and any actual owner outcome rather than a display status.


<!-- Proposed façade reconciliation; predecessor bytes preserved. -->

# Ownership

This file owns the documentary mapping of the current flat module `rust/crates/domains/accounting/src/facts.rs` to the master-planned future façade `rust/crates/domains/accounting/src/facts/mod.rs` (master `rust/crates/domains/accounting/ACCOUNTING-DESIGN.md:595`). The current flat module remains the single active implementation. Current source SHA-256: `65e7cf6a221048f1ff62e09e5d4552d34bd254b5f4a6cc4f515c6e9c37b77a12`, predecessor design SHA-256: `03f0b46c18ca8a33a39cfb876a4cd4f8624065e11d53b1c77a072d6367580416`. The current owner contract describes: Keep typed observations separate from derived assertions and require exact unit, source revision and dates in evidence.

The future façade is specified here in place, rather than adding a duplicate `mod.rs.md` beside active flat source. Exact master direct-child design closure: 10 of 10 paths present, inspected and hashed below. This is a proposed migration façade contract, not permission to move source or release runtime behavior.

# Does not own

This file does not own an additional implementation of the module, actual migration or authority change. Preserve the existing owner and all established cross-crate boundaries. Detailed semantics remain in the current flat contract and linked child contracts; the façade coordinates names and stable interface compatibility only.

# Invariants

- One active Rust module path for the existing family. Do not register both flat `facts.rs` and nested `mod.rs` as competing modules; code remains unchanged until the actual implementation migration has its own review and tests.
- Baseline source anchors (observed public or crate-visible declarations, not an assertion of exhaustive call-site compatibility): `record_fact` (L303).
- Every required direct child is explicitly accounted for. Parent routing may only expose reviewed child interfaces and must preserve existing exported meanings and record identities. A child document's presence is not evidence of execution.

# Integration

```text
existing callers and authoritative owner inputs
    ↓
facts flat-to-planned façade mapping
    ↓
reviewed future child contracts and unchanged owner outputs
```

Exact planned direct children, under the eventual implementation directory:

- [`economic_event.rs.md`](facts/economic_event.rs.md) (SHA-256 `452f42952b2261a9c9299feb1622cc8416c955e1c264bc949c8956a46b7ba9a8`).
- [`business_fact.rs.md`](facts/business_fact.rs.md) (SHA-256 `9a7a2f5f0ae23ee24a4ff8898695d44a80aca33f656309467e56a8a79a9fb178`).
- [`source.rs.md`](facts/source.rs.md) (SHA-256 `6a2215bb2eb6ad2c2719c58e57c5c20ee360de975e9926f5e20a6aa3b290f5af`).
- [`provenance.rs.md`](facts/provenance.rs.md) (SHA-256 `8291b61896a7b82460386576a24b09f21bcbd7407a42a0b0b402444e44ad903d`).
- [`lifecycle.rs.md`](facts/lifecycle.rs.md) (SHA-256 `4411b2adad212249a9fc1085c32576693c4a5ab2b33a8f34dc18b07a57b5bd33`).
- [`validation.rs.md`](facts/validation.rs.md) (SHA-256 `c8b28a8f72d3cdd61e87b7a715f19a90a264384778434cfcec81efdd8e3c944f`).
- [`classification.rs.md`](facts/classification.rs.md) (SHA-256 `07bc529b24eb62df9834a2a528692b78b9d854b8ba411cabd7cce393fb24e7a4`).
- [`duplicate_detection.rs.md`](facts/duplicate_detection.rs.md) (SHA-256 `4a66b8f4d7e9b025b2f0268d9ab7a3900034bb29845197dd00f42ed98a74af8f`).
- [`corrections.rs.md`](facts/corrections.rs.md) (SHA-256 `fce3ca027115c55c14d7ce73175ee695f4854a6da5c44f1dfde0941b14d47f89`).
- [`mod.rs.md`](facts/types/mod.rs.md) (SHA-256 `d6c67eda307a13d2d24fb788ed523014abf9ebc7ab166d27c584e16088cdbe7c`).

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

**Proposed EXT142-FACADE-4297 (NotRun).** Compare the pinned `record_fact` declaration at source line 303 and all inventoried caller-visible names against the eventual nested façade in an isolated implementation candidate. Check the module-specific behavior described above and the exact child acceptance cases independently; preserve current public paths and qualified outputs, detect missing or duplicated exports, and assert only one Rust module registration is active. Existing local test names observed: `money_spent_is_posted_as_the_cost_it_was_out_of_the_account_it_left`, `money_received_is_posted_into_the_account_it_landed_in`, `the_words_are_matched_the_way_a_person_writes_them`, `words_that_match_nothing_are_refused_with_what_the_book_holds`, `words_that_answer_to_two_accounts_ask_which_rather_than_choosing`, `a_fact_that_does_not_say_which_cost_asks_for_one`, `a_book_keeping_two_money_accounts_asks_which_one`, `a_book_with_no_money_account_is_told_to_register_one`, `a_rehearsal_answers_the_posting_and_posts_nothing`, `a_closed_month_is_refused_in_words`, `an_amount_of_nothing_is_refused`, `what_happened_has_to_be_one_of_the_facts_the_engine_knows`, `money_from_a_customer_who_owes_settles_the_debt_instead_of_earning_it_twice`, `a_rehearsed_settlement_posts_nothing_and_names_the_debt_it_would_clear`, `the_same_settlement_twice_is_refused_rather_than_paid_twice`, `money_to_a_supplier_who_is_owed_pays_the_bill_instead_of_charging_the_cost_again`, `a_rehearsed_payment_names_the_bill_it_would_pay_and_pays_nothing` No source migration, build, or runtime acceptance was performed.
