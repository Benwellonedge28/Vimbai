# discounts.rs design contract

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Discount rules of a Book.

| Rule | Where it is tested |
| --- | --- |
| A minimum that cannot be read is an error; it was zero before, so every invoice had the discount | `a_minimum_that_cannot_be_read_does_not_give_the_discount_to_everyone` |
| Every rule of the Book is used, not the newest 500 | Not tested in this file; the reading itself is tested in the database part |
| A percentage is rounded to the places of the invoice's currency, which the caller passes | The tests in this file, with two places |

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


## Candidate 127: future-split facade boundary (NotRun)

Future discount catalogue preserves declared rule edition, candidate discount evidence and historical review labels separately from issued amounts or actual adjustments. Existing flat discounts.rs remains the sole active implementation root; existing public paths remain unchanged until separately reviewed migration.

Exact direct children from the [owner master](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/invoicing/INVOICING-DESIGN.md#L773): application/mod.rs, applied_discount.rs, discount.rs, discount_registry.rs, discount_rule.rs, discount_version.rs, eligibility/mod.rs, evaluation/mod.rs, types/mod.rs.

**Proposed file-specific acceptance (NotRun).** Discount D1/v1 historical reviewed label, D1/v2 missing approval evidence; no change to original invoice amounts.

### Archived future module semantics retained; proposed only

### Ownership

This file owns the discounts module surface contract for Invoicing `discounts`. The planned target `src/discounts/mod.rs` appears in the [pinned master](../INVOICING-DESIGN.md) at source line 773.

### Does not own

This file does not own receipt execution, custody, issuing regulatory determinations, Taxation methodology, Accounting recognition, Ledger posting or access grants.

### Invariants

Pin approved price, discount order, tax policy and rounding basis per edition. Preserve exact arithmetic via owners and explicit residuals. Missing tax or currency evidence blocks qualified issuance rather than falling back to a rate. Expose declared child interfaces: `application/`, `applied_discount.rs`, `discount.rs`, `discount_registry.rs`, `discount_rule.rs`, `discount_version.rs`, `eligibility/`, `evaluation/`, `types/`. Import is inert and cannot approve or move money. Keep the [existing flat module](discounts.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

### Integration

```text
approved price, discount, terms and Taxation evidence
   ↓
discounts module surface
   ↓
exact invoice pricing and corrections
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

### Scalability

No semantic limit is imposed on eligible discounts module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

### Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

### Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

### Errors

Return `PriceUnavailable`, `TaxBasisUnknown`, `PrecisionUnsupported`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

### Serialization

Version `PriceEdition`, `RuleOrder`, `LineId`, `Unit`, `Currency`, `ExactAmount`, `TaxBasis`, `ApprovalRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

### Testing

Apply [L](../INVOICING-ACCEPTANCE-159.md#l) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.


<!-- Proposed façade reconciliation; predecessor bytes preserved. -->

# Ownership

This file owns the documentary mapping of the current flat module `rust/crates/domains/invoicing/src/discounts.rs` to the master-planned future façade `rust/crates/domains/invoicing/src/discounts/mod.rs` (master `rust/crates/domains/invoicing/INVOICING-DESIGN.md:773`). The current flat module remains the single active implementation. Current source SHA-256: `54bdbb14844eed8fba64df401ac1fcfc2b3b7b1f0d52ca3bf5ff75cf36888546`, predecessor design SHA-256: `ae5d11c9c81c83e70eda921dc2259235170c38eecb31c80902377ba828e7d4ed`. The current owner contract describes: Evaluate versioned qualified terms at approved effective cut and preserve amount/rounding evidence.

The future façade is specified here in place, rather than adding a duplicate `mod.rs.md` beside active flat source. Exact master direct-child design closure: 5 of 5 paths present, inspected and hashed below. This is a proposed migration façade contract, not permission to move source or release runtime behavior.

# Does not own

This file does not own an additional implementation of the module, actual migration or authority change. Preserve the existing owner and all established cross-crate boundaries. Detailed semantics remain in the current flat contract and linked child contracts; the façade coordinates names and stable interface compatibility only.

# Invariants

- One active Rust module path for the existing family. Do not register both flat `discounts.rs` and nested `mod.rs` as competing modules; code remains unchanged until the actual implementation migration has its own review and tests.
- Baseline source anchors (observed public or crate-visible declarations, not an assertion of exhaustive call-site compatibility): `DISCOUNT_RULE` (L26), `Applied` (L34), `save_discount` (L151), `discount_rules` (L302), `quote_discounts` (L312), `apply_for` (L332), `asked_rules` (L365), `rule_date` (L419).
- Every required direct child is explicitly accounted for. Parent routing may only expose reviewed child interfaces and must preserve existing exported meanings and record identities. A child document's presence is not evidence of execution.

# Integration

```text
existing callers and authoritative owner inputs
    ↓
discounts flat-to-planned façade mapping
    ↓
reviewed future child contracts and unchanged owner outputs
```

Exact planned direct children, under the eventual implementation directory:

- [`discount.rs.md`](discounts/discount.rs.md) (SHA-256 `f84bf725082eee0875bc8bd448a6bfef3b06982f23d534379b35aa56f5cb6be5`).
- [`discount_rule.rs.md`](discounts/discount_rule.rs.md) (SHA-256 `04c99eb784ca496368c3f487da6b160e4d3ea77d9933e606cad783b5331506ba`).
- [`discount_registry.rs.md`](discounts/discount_registry.rs.md) (SHA-256 `fd3d55aca87437f91b71f39c44dc391546ef62ec8eeb728f0327816ab5f2a095`).
- [`discount_version.rs.md`](discounts/discount_version.rs.md) (SHA-256 `9ac82797e504902df9060ad2f54dc733b84864bb1ecccf858ab1b5af7b14ae17`).
- [`applied_discount.rs.md`](discounts/applied_discount.rs.md) (SHA-256 `378a17f83a57b7b43b0b28a239998cf93e0f25633c64b69e76dfb91689a0d319`).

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

**Proposed EXT142-FACADE-8387 (NotRun).** Compare the pinned `DISCOUNT_RULE` declaration at source line 26 and all inventoried caller-visible names against the eventual nested façade in an isolated implementation candidate. Check the module-specific behavior described above and the exact child acceptance cases independently; preserve current public paths and qualified outputs, detect missing or duplicated exports, and assert only one Rust module registration is active. Existing local test names observed: `a_percentage_for_every_customer_comes_off_every_invoice_without_being_asked`, `a_sum_of_money_can_be_given_to_the_customers_named_and_no_one_else`, `a_rule_can_wait_until_an_invoice_is_worth_it`, `an_offered_discount_is_never_assumed_and_comes_off_when_it_is_named`, `two_discounts_take_off_in_the_order_they_were_declared`, `a_rule_that_would_take_the_whole_invoice_is_refused_rather_than_leaving_nothing`, `a_discount_is_refused_when_its_value_kind_or_customers_make_no_sense`, `a_discount_stops_applying_after_the_day_it_was_given_until`, `the_quote_reads_what_would_come_off_without_raising_an_invoice`, `a_discount_that_never_stops_is_refused_because_it_would_outlive_its_reason` No source migration, build, or runtime acceptance was performed.
