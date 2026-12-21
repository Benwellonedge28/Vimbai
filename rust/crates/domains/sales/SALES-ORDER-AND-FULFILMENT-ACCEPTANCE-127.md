# Ownership

This file owns the Sales Rev127 acceptance fixtures, case qualifications and implementation gates.

# Does not own

This file does not own safety authority, operational control, deployment approval, legal interpretation or posting.

# Invariants

Sales is design-only at `2187ba166dcc30a77bdfd54f24547caff9a3f0cb`. A receipt must be scoped by emitter, operation, kind, payload revision and processing outcome. No optimistic display status constitutes proof.

# Integration

```text
synthetic commercial operator, network and demand fixtures
   ↓
Sales authority and recovery acceptance suite
   ↓
Sales implementers and owner-port test harness
```

# Scalability

No semantic limit is imposed on valid service or trip history. Exercise multi-page cases with scoped cursor, TTL/expiry and a fixed authorized snapshot.

# Determinism

Pin effective editions, clock, civil timezone and accepted source order; replay duplicates and deliberately reversed client delivery.

# Resource safety

Use safe Rust; inject faults in isolated tests and narrowly scope credentials. Do not use real vehicles, infrastructure or operating credentials.

# Errors

Test authorization, incompatible editions, competing writes and unknown outcomes separately. Read pending original operation before retry.

# Serialization

Keep machine-readable state, source ID, units and effective time in fixtures; check exact replay and retained prior payload compatibility.

# Testing

## Handoff qualification

S127-B: valid USD40 V1 quote converts once at V1 despite USD45 V2; reject wrong Book or expired edition.

Pinned owner: `rust/crates/domains/sales/SALES-DESIGN.md`. This suite does not assert that a crate is active at this path. Use only isolated synthetic fixtures. The original named cases are preserved and remain **NotRun**. Static checks do not qualify implementation.

All nine acceptance fixtures are **NotRun**. Pinned Assets, Workflow, Budgeting and Costing test results qualify only their own implementations. Pinned Invoicing can return paid from a locally recorded invoice payment while explicitly returning journal_posted false. Treat this as an invoice-owner status, not independent settlement or posting proof.

### S127-A

**Book and customer scope.** Configure Personal, Household, Community, Hustle, Sole Trader and Company with independent authorized grants. One matching customer label in another tenant must not resolve. Revoked caller cannot view a prior receipt by replay even if original operation is known.

### S127-B

**Immutable accepted commercial terms.** Issue quote V1 at USD 40 and V2 at USD 45. Accept still-valid V1 under exact policy then convert once to one order. Issuing V2 alone must not reprice or convert V1. Expired or wrong-Book versions are rejected.

### S127-C

**Stale approval.** Approve an order at quantity four with frozen revision. Change quantity to five then attempt application with original approval; reject without updates. Fresh scoped approval allows single application using expected revision.

### S127-D

**Shipment, delivery and acceptance.** Order ten units; owner proves eight dispatched, seven delivered, six accepted and one refused. Show six accepted and four remaining unless independently released; shipment is not delivery or acceptance. Replaying receipt does not increase any count.

### S127-E

**Last unit and outcome uncertainty.** Race two orders for one qualified inventory unit. At most one accepts the stock reservation. A timeout of the winning operation must be resolved under its original scope before attempting new writes. Rejected order remains a distinct commercial outcome.

### S127-F

**Partial cancellation.** Cancel three outstanding units of an order with six already accepted and four outstanding. Preserve six accepted and one open after valid cancellation; stock release is a separate receipt and no refund is inferred.

### S127-G

**Returns and exchanges.** Receive only one of two authorized return units and reject a second same-line over-return. Keep one returned, one pending, no inferred restock. Replacement order and credit note stay distinct; a credit note does not settle a refund.

### S127-H

**Paid label versus posting.** Local invoice records USD 25 covering the outstanding amount and returns paid, with journal_posted false. Sales shows owner-reported invoice status without claiming independent settlement or posted journal. Drop a qualified owner reply after commit and resolve original operation without duplication.

### S127-I

**Exact prices and discounts.** Accept explicit USD 0.03 bundle allocation at USD 0.01 and USD 0.02 under approved policy; replay preserves both. Mixed currency without owner conversion and absent tax basis do not silently default. Draft override without approval cannot change accepted amount.
