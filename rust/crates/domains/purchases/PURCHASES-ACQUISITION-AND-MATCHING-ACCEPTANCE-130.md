# Ownership

This file owns the Purchases Rev130 acceptance fixtures, case qualifications and implementation gates.

# Does not own

This file does not own safety authority, operational control, deployment approval, legal interpretation or posting.

# Invariants

Purchases is design-only at `2187ba166dcc30a77bdfd54f24547caff9a3f0cb`. A receipt must be scoped by emitter, operation, kind, payload revision and processing outcome. No optimistic display status constitutes proof.

# Integration

```text
synthetic commercial operator, network and demand fixtures
   ↓
Purchases acquisition and matching acceptance suite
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

P130-C: 12 ordered and 10 received with nine accepted leaves three units awaiting acceptance; replay cannot increase counts.

Pinned owner: `rust/crates/domains/purchases/PURCHASES-DESIGN.md`. This suite does not assert that a crate is active at this path. Use only isolated synthetic fixtures. The original named cases are preserved and remain **NotRun**. Static checks do not qualify implementation.

All nine acceptance fixtures are **NotRun**. Pinned Assets, Workflow, Budgeting and Costing test results qualify only their own implementations. Pinned Costing persists a job cost entry before updating the job aggregate. A qualified purchase or cost entry receipt cannot prove that the aggregate was refreshed, a payable was independently recognized or a journal posted.

### P130-A

**Supplier identity and Book scope.** Give two Books a supplier named Market Supply and the same supplier invoice number from different qualified issuers. The records remain distinct. A profile change from Hustle to Sole Trader in the same Book preserves history without adding authority; a separate Company Book never inherits supplier approval.

### P130-B

**Approval tied to exact revision.** Approve PO for 12 units at USD 2.50. Change supplier or price on revision V2 and replay V1 approval. Refuse the stale approval and do not reserve, receive, match or post. New scoped approval qualifies only after proper owner checks.

### P130-C

**Partial receipt and independent quality.** Order 12 units, supplier dispatches 10 and warehouse records 10; inspection accepts 9 and holds 1. Show 9 accepted and 3 remaining authorized acceptance with 1 of them received but held. Supplier dispatch and warehouse quantity do not grant payable status. Replay does not increase counts.

### P130-D

**Return and credit are independent.** Authorize return of two of nine accepted units, supplier receives one, independently issues credit for one, and no refund receipt exists. Keep each scope distinct; if the same return is replayed do not consume eligibility twice. Cancellation can cover only explicitly eligible outstanding units.

### P130-E

**Discrepant bill and exact price.** With accepted 9 units at USD 2.50 and supplier invoice for USD 25.00, only USD 22.50 is supported. Report USD 2.50 variance; held unit cannot qualify without evidence. Equal invoice amount from wrong supplier/Book or incompatible unit still fails, even within numeric tolerance.

### P130-F

**Agreement headroom and lost reply.** Procurement approved release for four units and only two remain after previous qualified acquisition. Two simultaneous attempts contend for final two. Only one consumes the qualified remainder; resolve lost reply by original operation, never reuse headroom until outcome known.

### P130-G

**Purchase confirmation and independent posting.** After local approval, owner accepted invoice is evidenced but posting outcome unknown. Purchases shows approved and not yet confirmed posted, with no payment inferred. Recover by original bill/operation ID before reissue; new custody/stock/liability changes require their own receipts.

### P130-H

**Recurring service and certified work.** Expected work/monthly schedule has three dated portions; only two qualified actuals and one buyer acceptance are present. Show scheduled three, observed two, accepted one. Replaying same calendar occurrence cannot create another acquisition.

### P130-I

**Charge and discount basis.** USD 0.03 authorized shared charge allocated USD 0.01 and USD 0.02 on the approved exact basis must sum once. Do not net unrelated currency or duplicate supplementary charge already included in unit price. Released retention and qualified rebate do not prove settled money.
