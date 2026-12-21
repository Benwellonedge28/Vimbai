# Ownership

This file owns acceptance for 903 new Invoicing file contracts at `2187ba166dcc30a77bdfd54f24547caff9a3f0cb` and compatibility with existing implementations.

# Does not own

This file does not own receipt execution, custody, issuing regulatory determinations, Taxation methodology, Accounting recognition, Ledger posting or access grants.

# Invariants

Existing [invoices](src/invoices.rs) writes the payment record before invoice update; its response explicitly says journal_posted is false. The qualified route must repair an interrupted update from original evidence rather than recording another payment. [Billing](src/billing.rs) has a legacy proration preview based on a fixed tier table; preserve wire compatibility while using qualified stored plan and period inputs for new decisions. [Discounts](src/discounts.rs) pins dated promotion rules and exact arithmetic; maintain compatibility and never change an issued edition.

- `rust/crates/domains/invoicing/src/billing/mod.rs.md` (planned; not present at the pinned draft head) overlaps [billing.rs](src/billing.rs). Keep the flat root active, add children first and move the root only atomically with public compatibility verified.
- `rust/crates/domains/invoicing/src/discounts/mod.rs.md` (planned; not present at the pinned draft head) overlaps [discounts.rs](src/discounts.rs). Keep the flat root active, add children first and move the root only atomically with public compatibility verified.
- `rust/crates/domains/invoicing/src/invoices/mod.rs.md` (planned; not present at the pinned draft head) overlaps [invoices.rs](src/invoices.rs). Keep the flat root active, add children first and move the root only atomically with public compatibility verified.

# Integration

```text
repository-pinned owner references and isolated synthetic fixtures
   ↓
Invoicing qualification and recovery
   ↓
qualified cash evidence and accounting owners
```

Implement explicit typed owner interfaces and receipt requirements first, then durable effect qualification, read projections, compatibility and cutover.

# Scalability

No semantic limit is imposed on legitimate records. Exercise 501+ authorized fixture entries with scoped budgets and preserve per-account and per-edition evidence.

# Determinism

Freeze source snapshots, scoped identities, exact amounts, policy editions and original operations. Run fail-and-retry cases with expected receipts and cutoffs.

# Resource safety

Use safe Rust and isolated fixture systems. Use only synthetic source records and inert providers. No live funds instructions, authorization, capture, remittance, collection action, financial posting or sending of notices.

# Errors

Record Pass, Fail, Blocked and NotRun per fixture and backend. Existing tests and structural verification do not qualify new controls.

# Serialization

Fixture evidence carries version, owner source, scoped reference, currency/unit, exact amounts, status and qualifying receipt.

# Testing

## Handoff qualification

K: approved issue allocates one frozen scoped invoice number, replay returns it without converting an unapproved quote.

Pinned owner: `rust/crates/domains/invoicing/Cargo.toml`. Use only isolated synthetic fixtures. The original named cases are preserved and remain **NotRun**. Static checks do not qualify implementation.

## K

**NotRun.** A quote for USD 100 is only a quote. Approved issuance creates one numbered invoice identified and frozen by scope; retry yields original issued result, not a second number.

## L

**NotRun.** A qualified price USD 100 minus an approved USD 5 discount yields USD 95 before explicit Taxation calculation. Replacing the price list does not change an already issued invoice.

## M

**NotRun.** Ten units observed but seven accepted at USD 2; candidate uses seven at USD 14. A duplicate billing tick does not issue a second invoice or charge anyone.

## N

**NotRun.** USD 100 issued and USD 30 observed: restore original decision after reply loss. Without independently qualified application still USD 100 due; after application USD 70, journal not posted until owner receipt.

## P

**NotRun.** Issue a USD 10 authorized credit note against original USD 100. Preserve original bytes and the correction separately; an unapproved draft notes no movement.

## Q

**NotRun.** A structurally valid invoice is rendered but dispatch evidence is absent. Keep Generated rather than Delivered; imported copies cannot create new issued invoice numbers.

## R

**NotRun.** Migrate two equal-value invoice rows with different customer IDs; swapped evidence blocks cutover. Revoked users cannot reveal invoice metadata from cached results.

## S

**NotRun.** Write payment record, interrupt before invoice update, and reconcile by original ID and actual durable records. Apply authorized effect once without duplicating evidence or pretending ledger was posted.
