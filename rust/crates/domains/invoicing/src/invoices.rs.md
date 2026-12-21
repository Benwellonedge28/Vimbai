# invoices.rs design contract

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
