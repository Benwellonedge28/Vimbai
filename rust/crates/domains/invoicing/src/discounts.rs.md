# discounts.rs design contract

**Contract:** TRUST6-041 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/invoicing/src/discounts.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Evaluate versioned qualified terms at approved effective cut and preserve amount/rounding evidence.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

DiscountTermUnavailable cannot choose arbitrary replacement. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-041-A1

Before expiry discounts eligible; after expiry no applied discount. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 113 readiness rider: Preserve original discount rule revision

[Review scope](../../../../../review/BATCH-113-SALE-STOCK-RECEIVABLES-PACKET.md). Existing design and scoped repository observations reconciled in this sale, stock and receivables packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `462992b96a941933bdaa04bec31eef96bf19f011`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Invoicing quote and issuance

**Typed input and preconditions:** Scoped customer, RuleRevision, effective invoice date, exact values; pinned quote pure relative to issuance and rules are date bounded..

**Required result:** Quote is read-only. Eligible issuance freezes rule, unit and exact reduction; later correction via explicit linked credit under policy.

**Failure/no-effect boundary:** New rule or expiry cannot rewrite a historical issued invoice.

**Acceptance cases (NotRun):**

- B113-10-A: USD100 less USD10 quote leaves no invoice or AR until issuance.
- B113-10-B: Rule expiration later does not change already issued USD90.


## Discount quotation and issued pricing basis

### Ownership

This file owns evaluation of eligible discount candidates against a pinned price and ordered rule edition.

### Does not own

This file does not own issuing invoices, tax calculation, payment execution or changing issued records.

### Invariants

Legacy quote returns pre/post discount and display lines against current rules. A new qualified quote binds Book, customer, exact price, currency, date and approved rule IDs and order. Issuance may accept only its governing quote and keeps original calculation facts; changing rules must not change prior issued evidence.

### Integration

~~~text
Qualified pricing snapshot and scoped discount rules
   ↓
Discount quotation and issued pricing basis
   ↓
Draft invoice pricing and Taxation input
~~~

### Scalability

Evaluate rules as a stable bounded iteration with resumable reads; no rule count defines eligibility.

### Determinism

Use declared order and exact running totals; do not identify approved rules by mutable names.

### Resource safety

Reject changed scope/rule editions; preserve existing readback and do not write issued records from quotation.

### Errors

RuleEditionChanged; QuoteScopeMismatch; CurrencyMismatch.

### Serialization

Record gross exact total, ordered applied rule refs, exact deduction and resulting pre-tax base with quote cut.

### Testing

**Proposed; NotRun.** Apply approved USD 5 against USD 100 for USD 95 before Taxation, issue under R1, then change rule under R2. The original issued price basis remains R1 and submitting its prior quote as R2 fails.

Provenance: pinned owner source, line 312; original design case `rust/crates/domains/invoicing/INVOICING-ACCEPTANCE-159.md#L`.
