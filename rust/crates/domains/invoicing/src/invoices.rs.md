# invoices.rs design contract

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

| Rule | Where it is tested |
| --- | --- |
| Total, discount and payment may only have the decimal places of the invoice's currency. An invoice that names none is in the Book's own | `an_invoice_in_yen_has_no_cents_and_one_in_dinars_has_three_places` |
| The total may differ from its lines by one smallest unit of the currency, and by nothing in a currency without decimals | same test, for the whole-unit case |
| An invoice is paid when what is due after the discount is paid. Until 2026-12-27 a discounted invoice stayed unpaid | `a_discounted_invoice_is_paid_when_what_is_due_has_been_paid` |
| What is due is worked out again when the total or the discount changes. Until 2026-12-27 a new total left it as it was | same test |
| An invoice says which money it is in (`total_currency`), also when that is the Book's own. An older one that does not is in what the Book kept first | `cash_and_invoices_follow_the_books_money` in `rust/apps/api-server/tests/money_of_the_book_http.rs`; the older one has no test yet |

**Batch 068 implementation handoff reconciliation.** Retain pinned invoice ID, status and cent-tolerance behavior on legacy routes; scheduled drafts do not reuse a legacy issue/post path. See [operation contracts](../../../../../review/BATCH-068-OPERATION-INDEX.md) and [acceptance method](../../../../../review/BATCH-068-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Contract:** TRUST6-042 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/invoicing/src/invoices.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Separate draft and issued exact revision with single owner decision; retain stable line IDs and original source provenance.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

InvoiceRevisionConflict prevents second issue. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-042-A1

Two issue attempts under same revision produce one authoritative result. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 113 readiness rider: Separate issued document and applied payment proofs

[Review scope](../../../../../review/BATCH-113-SALE-STOCK-RECEIVABLES-PACKET.md). Existing design and scoped repository observations reconciled in this sale, stock and receivables packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `335e05b4be96c757ee25c456bca5050f47399593`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Invoicing documents, Receivables applications and durable owner

**Typed input and preconditions:** Book, Customer, InvoiceId, Currency and doc revision, exact payment observation and application receipt; pinned requires customer and unique number and records invoice payments..

**Required result:** Retain issued identity and apply exact receipt once; expose pending receipts independently from qualified outstanding amount.

**Failure/no-effect boundary:** Duplicate or unknown owner application never credits twice or starts another identity.

**Acceptance cases (NotRun):**

- B113-09-A: Issued USD100 with qualified application USD30 leaves USD70.
- B113-09-B: Payment record USD30 without required posting/application evidence leaves qualified AR USD100.


## Repair invoice application without a second payment row

### Ownership

This file owns issued-invoice view repair from exact durable payment-application links.

### Does not own

This file does not own authorizing payment, administering receivables, or ledger posting.

### Invariants

Legacy record_invoice_payment creates a service-generated payment row before updating the invoice and returns journal_posted false. Qualified repair after a missing reply first resolves original application ID and immutable invoice identity; use only durable application proof and apply at most once. If row exists but application authority cannot confirm, preserve it as observed/unreconciled, not paid. Never infer a new application from invoice number and equal amount.

### Integration

~~~text
Original invoice application request and authority receipt
   ↓
Repair invoice application without a second payment row
   ↓
Invoice balance projection and support
~~~

### Scalability

Rebuild per-invoice projections at a stable cutoff; incomplete payment scan cannot prove settled.

### Determinism

Bind original operation, exact immutable issued invoice, customer scope, receipt revision and Money.

### Resource safety

Use safe Rust, guarded projection update and read-back without resubmitting the payment.

### Errors

ApplicationUnresolved, InvoiceIdentityMismatch, ReplayPayloadConflict.

### Serialization

Issued invoice ID, observation ID, original application receipt, exact amount/currency and projection revision.

### Testing

**Proposed; NotRun.** Interrupt after payment row for USD 30 against a USD 100 invoice but before update. Keep USD 100 until owner application is confirmed; then USD 70, one payment row, and no assumed posting.


## Candidate 127: future-split facade boundary (NotRun)

Future invoice catalogue preserves draft/issued identity, original exact amounts and owner receipt references separately from actual issue, edit, posting or collection. Existing flat invoices.rs remains the sole active implementation root; existing public paths remain unchanged until separately reviewed migration.

Exact direct children from the [owner master](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/invoicing/INVOICING-DESIGN.md#L500): creation/mod.rs, invoice.rs, invoice_header.rs, invoice_reference.rs, invoice_registry.rs, invoice_snapshot.rs, invoice_type.rs, invoice_version.rs, lifecycle/mod.rs, lines/mod.rs, totals/mod.rs, validation/mod.rs.

**Proposed file-specific acceptance (NotRun).** I1/v1 issued historical record and I1/v2 proposed amendment remain distinct; no original revision or financial outcome changed.

### Archived future module semantics retained; proposed only

### Ownership

This file owns the invoices module surface contract for Invoicing `invoices`. The planned target `src/invoices/mod.rs` appears in the [pinned master](../INVOICING-DESIGN.md) at source line 500.

### Does not own

This file does not own receipt execution, custody, issuing regulatory determinations, Taxation methodology, Accounting recognition, Ledger posting or access grants.

### Invariants

Keep draft, quote, proforma, issued invoice and business acceptance separate. Bind numbering to authorized scope and original issuance key. Frozen issued lines, amount/currency and IDs never silently change; amendments are append-only. Expose declared child interfaces: `creation/`, `invoice.rs`, `invoice_header.rs`, `invoice_reference.rs`, `invoice_registry.rs`, `invoice_snapshot.rs`, `invoice_type.rs`, `invoice_version.rs`, `lifecycle/`, `lines/`, `totals/`, `validation/`. Import is inert and cannot approve or move money. Keep the [existing flat module](invoices.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

### Integration

```text
qualified customer, exact source lines and authorized issuance
   ↓
invoices module surface
   ↓
immutable issued invoice and document views
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

### Scalability

No semantic limit is imposed on eligible invoices module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

### Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

### Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

### Errors

Return `IssuanceDenied`, `NumberConflict`, `LineEvidenceMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

### Serialization

Version `InvoiceId`, `CustomerId`, `BookScope`, `Edition`, `NumberingSeries`, `LineId`, `Amount`, `Currency`, `AuthorityRef`, `IssuedAt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

### Testing

Apply [K](../INVOICING-ACCEPTANCE-159.md#k) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.


<!-- Proposed façade reconciliation; predecessor bytes preserved. -->

# Ownership

This file owns the documentary mapping of the current flat module `rust/crates/domains/invoicing/src/invoices.rs` to the master-planned future façade `rust/crates/domains/invoicing/src/invoices/mod.rs` (master `rust/crates/domains/invoicing/INVOICING-DESIGN.md:500`). The current flat module remains the single active implementation. Current source SHA-256: `29bc0d9aeb358d23a212bfe2b7515f80fcbced6dec0eaec8c8f7db9b637def22`, predecessor design SHA-256: `07089374edf1c32c52e9af0b5820bc44ec9576c7417a6b4bbfe02087ec867ddc`. The current owner contract describes: Separate draft and issued exact revision with single owner decision; retain stable line IDs and original source provenance.

The future façade is specified here in place, rather than adding a duplicate `mod.rs.md` beside active flat source. Exact master direct-child design closure: 7 of 7 paths present, inspected and hashed below. This is a proposed migration façade contract, not permission to move source or release runtime behavior.

# Does not own

This file does not own an additional implementation of the module, actual migration or authority change. Preserve the existing owner and all established cross-crate boundaries. Detailed semantics remain in the current flat contract and linked child contracts; the façade coordinates names and stable interface compatibility only.

# Invariants

- One active Rust module path for the existing family. Do not register both flat `invoices.rs` and nested `mod.rs` as competing modules; code remains unchanged until the actual implementation migration has its own review and tests.
- Baseline source anchors (observed public or crate-visible declarations, not an assertion of exhaustive call-site compatibility): `CUSTOMER` (L33), `INVOICE` (L35), `PAYMENT` (L37), `STATUSES` (L40), `INVOICE_DATE_KEY` (L46), `customer_known` (L50), `create_invoice_customer` (L131), `invoice_customers` (L167), `invoice_customer` (L177), `update_invoice_customer` (L191), `delete_invoice_customer` (L208), `create_invoice` (L232), `invoices` (L343), `invoice` (L348), `update_invoice` (L359), `delete_invoice` (L404), `record_invoice_payment` (L419), `invoice_payments` (L478).
- Every required direct child is explicitly accounted for. Parent routing may only expose reviewed child interfaces and must preserve existing exported meanings and record identities. A child document's presence is not evidence of execution.

# Integration

```text
existing callers and authoritative owner inputs
    ↓
invoices flat-to-planned façade mapping
    ↓
reviewed future child contracts and unchanged owner outputs
```

Exact planned direct children, under the eventual implementation directory:

- [`invoice.rs.md`](invoices/invoice.rs.md) (SHA-256 `7e52fda3d2e308b1328a1ada7af4802f63415c672ab63823001a75fcb0988504`).
- [`invoice_registry.rs.md`](invoices/invoice_registry.rs.md) (SHA-256 `2290130eaba421baa3ae3c9bbce9b985ef19cb0a61116d08ef7dd90a223d33fd`).
- [`invoice_header.rs.md`](invoices/invoice_header.rs.md) (SHA-256 `bc1bdf1822a195fac2cf3bf6ded3ae12c9a72e369d0ca1667448d9e66697417e`).
- [`invoice_reference.rs.md`](invoices/invoice_reference.rs.md) (SHA-256 `738b27519b2c5beef812e45da35c481fd56890ea3ffcf98bcaa9214b4f8c51f0`).
- [`invoice_type.rs.md`](invoices/invoice_type.rs.md) (SHA-256 `30297930e8bb0b334e449fd93723aabe80457f7ef78a6f730cb2b0abd3ad8d6d`).
- [`invoice_version.rs.md`](invoices/invoice_version.rs.md) (SHA-256 `db8501d83837ce1bd359067aeaac4be4a1b0cd2162ec61d8d9e4df38461a40f9`).
- [`invoice_snapshot.rs.md`](invoices/invoice_snapshot.rs.md) (SHA-256 `cd6ae9754ef5ae96dcca827f58702eb21e6e5149497bb83c22fff24e313e2cb1`).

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

**Proposed EXT142-FACADE-8388 (NotRun).** Compare the pinned `CUSTOMER` declaration at source line 33 and all inventoried caller-visible names against the eventual nested façade in an isolated implementation candidate. Check the module-specific behavior described above and the exact child acceptance cases independently; preserve current public paths and qualified outputs, detect missing or duplicated exports, and assert only one Rust module registration is active. Existing local test names observed: `an_invoice_keeps_the_money_it_was_raised_in_and_the_rate`, `a_rate_that_is_not_a_rate_is_refused_when_the_invoice_is_raised`, `a_customer_is_known_by_one_identifier`, `an_invoice_must_bill_a_customer_and_match_its_lines`, `a_payment_is_recorded_and_settles_the_invoice_it_covers`, `a_discount_is_taken_off_what_the_customer_owes_and_never_more_than_the_invoice`, `a_discount_of_the_whole_invoice_is_refused_because_nothing_is_left_to_bill`, `a_discount_below_nothing_is_refused_rather_than_becoming_a_surcharge`, `a_discount_can_be_changed_afterwards_and_what_is_owed_moves_with_it`, `raising_an_invoice_gives_the_compulsory_discount_and_says_where_it_came_from`, `a_discount_given_by_hand_is_recorded_beside_the_rules_that_came_off` No source migration, build, or runtime acceptance was performed.
