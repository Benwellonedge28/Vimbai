# Ownership

This file owns the Sales Rev128 acceptance fixtures, case qualifications and implementation gates.

# Does not own

This file does not own safety authority, operational control, deployment approval, legal interpretation or posting.

# Invariants

Sales is design-only at `2187ba166dcc30a77bdfd54f24547caff9a3f0cb`. A receipt must be scoped by emitter, operation, kind, payload revision and processing outcome. No optimistic display status constitutes proof.

# Integration

```text
synthetic commercial operator, network and demand fixtures
   ↓
Sales channels and commercial profiles acceptance suite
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

S128-B: resumed weighted basket explicitly accepts changed exact price; replay applies once; synchronization does not prove Inventory or posting.

Pinned owner: `rust/crates/domains/sales/SALES-DESIGN.md`. This suite does not assert that a crate is active at this path. Use only isolated synthetic fixtures. The original named cases are preserved and remain **NotRun**. Static checks do not qualify implementation.

All nine acceptance fixtures are **NotRun**. Pinned Assets, Workflow, Budgeting and Costing test results qualify only their own implementations. Pinned Invoicing can return paid from a locally recorded invoice payment while explicitly returning journal_posted false. Treat this as an invoice-owner status, not independent settlement or posting proof.

### S128-A

**Auction close, award and sale.** Two bid records arrive in reverse delivery order, one tied and one late at the closing instant. Apply pinned tie rules to eligible bids only; a reserve shortfall yields no award. Approved award may convert once to a Sales order. An award or local payment label never posts.

### S128-B

**Offline retail and duplicate intake.** Capture 1.250 kg in a suspended basket, resume at new pricing and require explicit acceptance of changed exact price. Duplicate POS/channel submissions with same canonical operation yield one sale; change the payload with same ID and reject. A POS synchronization outcome does not establish stock movement or posting.

### S128-C

**Consignment title and commission.** Receive ten units in custody without title, sell six and document four still unsold. Only separately qualified title evidence changes title. Commission basis uses approved exact six-unit sale under pinned terms; commission approved, paid and posted outcomes stay separate.

### S128-D

**Six Books, one workflow.** Apply profile defaults in Personal, Household, Community, Hustle, Sole Trader and Company while using the same canonical order ID, version and guard semantics. A profile change never grants authority. A stale approval or missing applicable independent policy blocks mutation. Hustle can capture provisionally offline without company registration.

### S128-E

**Project and warranty evidence.** Deliver ten milestone units and obtain approval for eight; send billing input for eight only under qualified terms. A later warranty request for one unit is not authorized repair, replacement, credit or refund. A case closure doesn't settle it.

### S128-F

**Intercompany and nonmonetary scope.** Create separate reciprocal sale and purchase evidence of the same nominal amount but in incompatible currencies; reconcile no payable or settlement until qualified matching exists. Represent USD cash and measured commodity consideration separately; a valuation alone proves neither transfer nor recognition.

### S128-G

**Independent entitlements.** An offline sale requests loyalty redemption and an elective plan upgrade. Capture intents once; do not consume points or change access until separate owner commitments. Retry unknown outcome with original request; no duplicated redemption or subscription.

### S128-H

**Multi-seller order and split delivery.** Map ten ordered units to seller A six and B four; A accepts five and B accepts two. Keep seven accepted and three outstanding, sharing no cross-seller customer data; any settled amount requires seller-specific evidence. Wholesale split semantics must not collapse residual units.

### S128-I

**Forecast is not actual performance.** Pin a USD 100 goal with USD 60 independently verified actual and one period gap. Show qualified actual with incomplete coverage; never project remaining USD 40 as verified unearned/won. Currency and period mismatches are explicitly incomparable.
