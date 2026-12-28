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

---

## Reconciled contract: Document valuation — document_money.rs

> Merged unchanged from the former design overlay. It was written against commit `0801fdb6807c99f985a6a8ace878cf9de42345c6`, so check its statements about existing behaviour against the current code first. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.

## Document valuation — document_money.rs

Status: D2 candidate; unclaimed local design; proposed interfaces, not implemented.
Source: rust/crates/common/src/document_money.rs
Commit: 0801fdb6807c99f985a6a8ace878cf9de42345c6
Blob: fabb46fc940676e3b61a220314d82361ecbcc5a0
Inspection: complete source.

### Source assessment
`exchange_rate(currency, Option<&Value>)` maps absent/null/empty text to None, converts numeric values through f64 and maps unsupported types to empty text. Positive rates only; error rendering rounds to six places and trims zeros. `named_currency` maps nonstrings to empty and uppercases text. No explicit target unit, quote provenance or effective instant is carried by these helpers.
### Proposed contract
Own document monetary input validation, not registry, rate sourcing, posting or permission enforcement. Define ParsedField<T> = Missing | ExplicitNull | Present(T); malformed values return FieldError(path, code). Parse document unit through currencies.rs.md and exact decimal rate through money.rs.md. Reject booleans, arrays, objects and blank strings in strict mode; compatibility handling must be versioned and recorded. A document valuation request contains source UnitId, target UnitId, exact amount, effective date, optional quote reference or explicit authorized manual rate. Resolve both units against pinned registry revision. A rate must be positive, finite, direction-bound and valid for effective date; no implicit inversion or default rate. Same-unit documents require identity valuation. Missing foreign-unit rate produces PendingValuation, not a postable receipt. Return validated valuation with original amount, exact rate, provenance, exact product, rounded amount, residual, policy and registry revisions. Persist with posting atomically under verified Book authority. Corrections are new linked events, not overwrites.
### Integration and migration
FX owns quote selection; common Money owns arithmetic; ledger owns posting and audit. Review actual callers and wire schema before replacing legacy functions. Legacy floats are marked precision-unverified; recover original decimal lexeme if available, otherwise require review for material postings. Never claim recovered digits. Preserve absent/null distinctions until schema policy resolves them. No remote lookup required when valid local evidence exists. Use bounded input and arithmetic budgets, sanitized errors, no cross-Book quote access without authorization. Failure leaves draft intact; retry uses same operation digest and pinned quote or explicit revaluation.
### Acceptance criteria
1. Boolean rate is invalid, not absent.
2. Blank rate is rejected in strict mode.
3. Large decimal string preserves every digit.
4. Zero and negative rates are refused.
5. Foreign-unit missing rate cannot post.
6. Reversed quote direction is rejected.
7. Same-unit valuation preserves exact source evidence.
8. Offline valuation reproduces pinned evidence.
9. Retry cannot create duplicate posting.
10. Legacy float provenance remains visible to authorized reviewers.

### Freeze gate
Resolve nested instructions, actual consumers, shared contracts and acceptance evidence before D4; explicit digest approval before D5. No runtime verification claimed.
