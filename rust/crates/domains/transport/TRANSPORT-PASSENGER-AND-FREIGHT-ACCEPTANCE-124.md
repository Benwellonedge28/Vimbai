# Ownership

This file owns the Transport Rev124 acceptance fixtures, case qualifications and implementation gates.

# Does not own

This file does not own safety authority, operational control, deployment approval, legal interpretation or posting.

# Invariants

Transport is design-only at `2187ba166dcc30a77bdfd54f24547caff9a3f0cb`. A receipt must be scoped by emitter, operation, kind, payload revision and processing outcome. No optimistic display status constitutes proof.

# Integration

```text
synthetic civilian operator, network and demand fixtures
   ↓
Transport passenger and freight acceptance suite
   ↓
Transport implementers and owner-port test harness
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

T124-A: four travelers produce three boardings and one unresolved observation; replay changes none, and alighting affects only the active leg.

Pinned owner: `rust/crates/domains/transport/TRANSPORT-DESIGN.md`. This suite does not assert that a crate is active at this path. Use only isolated synthetic fixtures. The original named cases are preserved and remain **NotRun**. Static checks do not qualify implementation.

All ten acceptance fixtures are **NotRun**. Pinned Assets, Workflow, Budgeting and Costing test results qualify only their own implementations. Pinned Invoicing records invoice payments locally; that record is not independent settlement or Ledger Services posting proof.

### T124-A

**Boarding is not ticket validation.** For a four-person group with three qualified boarding events and one unknown scan, publish three boarded and one unresolved. Replaying one event changes no count; a separate authorized alighting for one passenger affects only their active leg.

### T124-B

**Competing offline use.** Two devices record provisional observations of one single-use fare. On reconnect, first qualified durable redemption consumes one unit; competing redemption receives conflict and a repeat of the winning request returns its original receipt. If the issuance was already revoked at the applicable cutoff, neither can be finalized.

### T124-C

**Fare versus funds.** A USD 30 accepted fare with a USD 5 adjustment proposal remains USD 30 until the adjustment is recognized by its owner. An accepted USD 25 charge is not payment or posting. A reconciliation input missing collection evidence is unknown, not USD 0.

### T124-D

**Partial custody.** Announce ten units, collect eight and offer seven for handoff. The receiving custodian accepts six and rejects one. Keep exactly six with the new custodian and two with the original custodian; identify two uncollected. Missing matching acceptance must not move any affected unit.

### T124-E

**Delivery and return receipts.** A planned courier attempt plus photo reference and coordinates is not delivery. A verified recipient accepts three of four parcels; route the fourth to a separately documented redelivery attempt and, if accepted by sender on return, mark returned without creating refund or restock.

### T124-F

**Baggage and property privacy.** One bag has origin release and missing destination acceptance. Keep transfer pending and do not report it delivered. A later claimant matching the description without qualified ownership or a different Book cannot retrieve restricted imagery or release an item.

### T124-G

**No implicit load clearance.** Record a civilian allocation candidate with an expired or missing qualified cargo compatibility reference. Return unresolved and no approved allocation. A current qualified acceptance may permit bookkeeping only, not physical movement or cargo handling.

### T124-H

**Independent administrative evidence.** Given a qualified reported border crossing but no permit or receiving authority acceptance for the cargo line, record crossing only. An unrelated authority document and an expired receipt cannot qualify that line.

### T124-I

**Assignment to closure.** A carrier accepts seven of ten requested units and provides competent proof for five. Keep two accepted but unfulfilled and three not accepted. For rental return or charter completion, retain earlier condition/usage evidence and recognize no payment from the status.

### T124-J

**Unknown after commit.** Drop an adapter reply after one durable custody or redemption mutation. Resolve using the original operation ID and request revision; an ingest acknowledgment is not proof. Reject same ID plus changed quantity and cross-scope reads without redispatch.
