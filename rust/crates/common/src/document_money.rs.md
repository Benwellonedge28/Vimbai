# Document currency and exchange-rate interpretation

Pinned source: [rust/crates/common/src/document_money.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/common/src/document_money.rs). Git blob `fabb46fc940676e3b61a220314d82361ecbcc5a0`.

**Observed at the pin.** named_currency and exchange_rate share name and explicit-rate interpretation across invoice and ledger consumers, returning optional Money or refusal.

**Implementation and preservation contract.** Retain consistent wire interpretation and reject unusable rates; not source of exchange-rate provenance or authorization.

**Acceptance and floor.** Absent rate, explicitly positive rate, nonpositive and malformed rate fixtures compared across document consumers.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../review/BATCH-098-CALCULATIONS-COVERAGE.md).


## Batch 103 readiness rider: Document rate provenance and typed absence

[Review scope](../../../../review/BATCH-103-NUMERICAL-EVIDENCE-PACKET.md). Existing design and scoped repository observations reconciled in this numerical evidence packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `fabb46fc940676e3b61a220314d82361ecbcc5a0`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Document services own original evidence; exact decimal representation remains in Common.

**Typed input and preconditions:** BookScope, DocumentRevision, FromCurrency, ToCurrency, ValueState and RateSourceId.

**Required result:** Return same-currency NoConversionRequired only after validating both currencies; else resolve one positive exact rate with explicit direction and source revision. Keep the original document unchanged.

**Failure/no-effect boundary:** Legacy exchange_rate maps several shapes to absence and uses as_f64 for numbers. Protected adapters distinguish malformed, missing, null, nonpositive and inexact transport without seeking a default.

**Acceptance cases (NotRun):**

- B103-03-A: A stated text quote USD→EUR of 0.825 converts an exact USD 2.00 to EUR 1.65 under the declared policy.
- B103-03-B: A numeric 0.825 and an object are InvalidTransport; a missing foreign quote is MissingRate rather than identity conversion.


## Batch 114 readiness rider: Keep vendor original amount and observed exact quote

[Review scope](../../../../review/BATCH-114-PURCHASE-PAYABLES-PACKET.md). Existing design and scoped repository observations reconciled in this purchase and payables packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `fabb46fc940676e3b61a220314d82361ecbcc5a0`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Common owns parsing primitives; Accounting qualifies basis

**Typed input and preconditions:** DocumentRevision, native and Book currencies, stated original rate, source and ExactAmount. Pinned helper accepts legacy JSON num through f64 and treats several shapes as no rate..

**Required result:** For qualified inputs require exact string rate and direction, positive provenance for foreign currency, original scale and issue cut. Same-currency identity only after validation.

**Failure/no-effect boundary:** Missing/invalid rate not implicit conversion. Do not silently refresh old carrying amount.

**Acceptance cases (NotRun):**

- B114-06-A: EUR100 with stated exact 1.20 USD/EUR freezes original USD120 carrying basis.
- B114-06-B: Numeric legacy rate may display compatibility result but cannot qualify exact transport in protected profile.


## Document-stated rate versus verified application basis

### Ownership

This file owns validation of stated currency/rate data and explicit presence distinctions.

### Does not own

This file does not own validating a market observation, setting settlement amount, or posting.

### Invariants

Legacy exchange_rate treats missing, null or empty as no stated rate and allows numeric compatibility. A qualified input retains distinctions for unstated, explicitly cleared, invalid, and positive stated rate. A stated rate is not qualified application or market evidence without source, date and orientation supplied by the owning caller.

### Integration

~~~text
Versioned document amount and its rate input
   ↓
Document-stated rate versus verified application basis
   ↓
Document accounting and FX decision owners
~~~

### Scalability

Validate fields independently in a bounded parse and preserve unresolved cases across import.

### Determinism

Bind original field and document edition, exact decimal, pair direction and intended date.

### Resource safety

Validate positive rates without guessing unity; keep quoted diagnostics separate from protected logs.

### Errors

RateNotStated, RateInvalid, RateBasisUnverified.

### Serialization

Document revision, amount currency, typed stated rate, pair and effective date when present.

### Testing

**Proposed; NotRun.** Positive stated 1.10 with no owner basis is preview only; explicit zero is invalid, null holds explicit clearance, and an absent rate does not imply one.
