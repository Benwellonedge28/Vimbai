# Ownership

This file owns the Purchases Rev131 acceptance fixtures, case qualifications and implementation gates.

# Does not own

This file does not own safety authority, operational control, deployment approval, legal interpretation or posting.

# Invariants

Purchases is design-only at `2187ba166dcc30a77bdfd54f24547caff9a3f0cb`. A receipt must be scoped by emitter, operation, kind, payload revision and processing outcome. No optimistic display status constitutes proof.

# Integration

```text
synthetic commercial operator, network and demand fixtures
   ↓
Purchases owner handoffs acceptance suite
   ↓
Purchases implementers and owner-port test harness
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

P131-A: separate USD100 billed, USD75 qualified liability and USD25 unmatched; require original-scope receipt to resolve posting.

Pinned owner: `rust/crates/domains/purchases/PURCHASES-DESIGN.md`. This suite does not assert that a crate is active at this path. Use only isolated synthetic fixtures. The original named cases are preserved and remain **NotRun**. Static checks do not qualify implementation.

All nine acceptance fixtures are **NotRun**. Pinned Assets, Workflow, Budgeting and Costing test results qualify only their own implementations. Pinned Costing persists a job cost entry before updating the job aggregate. A qualified purchase or cost entry receipt cannot prove that the aggregate was refreshed, a payable was independently recognized or a journal posted.

### P131-A

**Received bill versus liability and posting.** Record vendor bill USD 100 and a qualified accepted receipt covering USD 75. Independent Accounting qualifies USD 75 as liability; no posting receipt exists and no funds settled. Show 100 billed, 75 qualified liability, 25 unresolved matching, posting unknown. A qualified posting receipt later matches exact original operation and scope, not simply amount.

### P131-B

**Advance and multiple settlement legs.** For original USD 30 advance, Treasury independently evidences USD 30 transferred and Payables applies USD 20. Show USD 10 unapplied and never apply again after retry. A separately confirmed different-currency leg remains separate without qualified conversion; local observations cannot prove transfer.

### P131-C

**Asset and digital classification.** Goods arrival and received supplier document interact with physical asset registration or digital access issuance. Qualified register entry does not prove commissioning or capitalization; login/invoice does not prove licence grant. Require competent authorization, original purchase scope and correct evidence edition.

### P131-D

**Budget headroom after interrupted release.** Budget owner reserved USD 50. Request USD 20 release then drop response. Keep headroom unresolved until qualified original cancellation/release is found; if it committed, release exactly once. Receipt or estimate from Purchase cannot approve spare budget.

### P131-E

**Lot and costs stay linked.** Receive 10 measured units, accept 9, hold 1. Match only eligible lots and exact units. An independently accepted USD 5 cost component without refreshed cost aggregate does not prove the total. Supplier serial/lot mismatch blocks conversion even when numbers match.

### P131-F

**Separate entities, currencies and consideration.** Cross-Book counterpart record for same nominal amount in a different currency does not reconcile without verified identity and conversion. Barter has two distinct accepted legs; neither valuation nor one leg implies reciprocal fulfilment. Approved import documents are not settlement.

### P131-G

**Independent tax and evidence scope.** Receive qualifying source invoice but missing tax decision and unqualified recycled-content statement. Keep tax and environmental dispositions unknown. Verify a document digest but wrong supplier scope; deny binding despite byte integrity and do not expose unrelated documents.

### P131-H

**Unknown cross-crate outcome and correction.** Lose a qualified invoice or stock outcome after durable owner commit. Lookup original operation and confirm if appropriate; no duplicate invoice/stock/ledger. Wrong scope or schema stays blocked. A correction must link original effect and qualified owner revision.

### P131-I

**Profile is not authority.** Exercise Personal, Household, Community, Hustle, Sole Trader and Company under explicit grants and shared receipt/matching lifecycle. Same-owner profile change retains original evidence. Company incorporation cannot share grant or automatically migrate liability, and optional capabilities never confer posting or payment rights.
