# document_currency.rs design contract

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Turns a document in another currency into the money of the Book.

| Rule | Where it is tested |
| --- | --- |
| The amount in the Book is rounded to the places of the Book's currency: none for yen, three for Kuwaiti dinars. Until 2026-12-27 it was always two | `a_book_in_yen_gets_no_cents_and_a_book_in_dinars_keeps_the_third_place` |
| A document amount with a part its currency does not have is refused, and so is an unknown currency | `a_document_with_a_part_its_money_does_not_have_is_refused` |
| A record that names no currency is in the Book's own | `a_record_that_names_no_money_is_in_the_books_own` |
| A Book whose settings cannot be read is an error. Until 2026-12-27 it was taken for a dollar Book | No test yet: the test store cannot fail a read |

**Contract:** TRUST6-028 · **Owner lane:** Accounting · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/document_currency.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Keep original and booked currency and amount, governed rate and rounding basis as separate exact fields.

## Boundary and compatibility

Accounting owns interpretation and posting proposals. Reuse Common Money and Calculations contracts; no duplicate posting authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

ConversionEvidenceMissing forbids default exchange rate. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-028-A1

Foreign document lacking approved quote generates no booked or posted amount. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 114 readiness rider: Preserve invoice register money beside Book carrying basis

[Review scope](../../../../../review/BATCH-114-PURCHASE-PAYABLES-PACKET.md). Existing design and scoped repository observations reconciled in this purchase and payables packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `4a0b0007dbbc04595fa753aba4e47c830df93bc1`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Accounting document-money presentation and Common exact semantics

**Typed input and preconditions:** Source DocumentMoney, BookMoney, original positive directed rate, document revision and quote/window; pinned keeps original fields in register while journal carries Book money..

**Required result:** Read independent native and carrying evidence and scope old documents, retain original rate even if current quotes change.

**Failure/no-effect boundary:** Cannot invent basis for missing rate or derive same currency from display label.

**Acceptance cases (NotRun):**

- B114-14-A: EUR100 at1.20 keeps EUR100 original and USD120 carrying.
- B114-14-B: New quote does not rewrite USD120 original basis.


## Retain both native and Book amounts

### Ownership

This file owns Versioned conversion projection.

### Does not own

This file does not own Picking a rate or qualifying settlement.

### Invariants

Foreign document must carry supported rate evidence; verify exact original amount and Book denomination rather than matching reflected totals.

### Integration

~~~text
Native document and approved conversion
   ↓
Retain both native and Book amounts
   ↓
Qualified posting consumers
~~~

### Scalability

Batch by currency and cut.

### Determinism

Pin original rate and rounding policy.

### Resource safety

No nominal currency equality.

### Errors

RateMissing, DenominationMismatch.

### Serialization

Native and converted decimal Money plus rate ref.

### Testing

**Proposed; NotRun.** Two equal numeric totals from different native currencies are not interchangeable on backend.
