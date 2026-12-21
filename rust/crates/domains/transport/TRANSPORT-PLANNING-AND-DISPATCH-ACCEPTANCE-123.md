# Ownership

This file owns the Transport Rev123 acceptance fixtures, case qualifications and implementation gates.

# Does not own

This file does not own safety authority, operational control, deployment approval, legal interpretation or posting.

# Invariants

Transport is design-only at `2187ba166dcc30a77bdfd54f24547caff9a3f0cb`. A receipt must be scoped by emitter, operation, kind, payload revision and processing outcome. No optimistic display status constitutes proof.

# Integration

```text
synthetic civilian operator, network and demand fixtures
   ↓
Transport planning and dispatch acceptance suite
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

T123-B: unknown accessibility cannot produce a candidate; qualified accessibility produces a proposal, not a booking.

Pinned owner: `rust/crates/domains/transport/TRANSPORT-DESIGN.md`. This suite does not assert that a crate is active at this path. Use only isolated synthetic fixtures. The original named cases are preserved and remain **NotRun**. Static checks do not qualify implementation.

All ten acceptance fixtures are **NotRun**. Pinned Assets, Workflow, Budgeting and Costing test results qualify only their own implementations. Pinned Offline Sync `sync.rs` reports accepted changes and sequence counters; these are not Dispatch receipts.

### T123-A

**Operator authority and Book scope.** Register one operator under each of Personal, Household, Community, Hustle, Sole Trader and Company with explicit Book grants; the profile alone must confer none. Attempt activation with an expired operating-right record, then provide a qualified current record. Activation must be rejected first; repeat grant lookup at historical dates without restoring revoked access.

### T123-B

**Unknown capability and unsupported configuration.** Define a civilian service requiring an approved accessibility capability. Give the resource an unknown, then an incompatible, then a qualified supported result. Only the third can feed a candidate; none creates a booking. Reject unknown mandatory schema majors and mixed-unit capacity without a qualified conversion.

### T123-C

**Capacity and facility allocation.** Start with 3 qualified slots in [08:00,09:00), including one accessible slot. Race two claims for that last accessible slot; exactly one wins, with no duplicate decrement. Adjacent [09:00,10:00) does not overlap, and a still-unknown owner outcome cannot free a committed slot.

### T123-D

**Route and topology revisions.** Use circular A→B→A with distinct A occurrence IDs, only directed edges and an approved initial route. Publish a new revision without B. An existing trip still refers to its original ordered stops; a planning query cannot manufacture reverse links or treat missing distance as zero.

### T123-E

**Planned service and partial completion.** Publish one service occurrence and accept evidence for 7 of 10 requested units. Keep 3 outstanding, retain completed units through a later cancellation and leave billing, settlement and posting unknown absent their independent receipts.

### T123-F

**Civil dates and publication.** Construct a timetable using a jurisdiction-neutral fixture with an offset transition, one duplicated wall time resolved by declared offset, and a same-day cancellation. Compare identical builds independent of record arrival order. Publication is bound to a committed edition; an unpublished altered timetable never replaces it in public read.

### T123-G

**Dispatch and concurrent assignment.** Race two authorized dispatch requests on one exclusive vehicle and driver at overlapping times. Only one can commit; the loser retains conflict evidence. A stale restarted writer cannot commit after its epoch is fenced; a manual dispatch must not bypass the same rules.

### T123-H

**Demand versus journey evidence.** Record a request for 4 and an authorized split; confirm 3 seats and keep 1 outstanding. A missing transfer scan does not establish successful or missed connection, and a neighbor-book request cannot retrieve travel details. Forecast output cannot repair the unconfirmed allocation.

### T123-I

**Subsidy and independent receipts.** An agreement permits 10 candidate rides, of which 7 carry qualified service evidence and 5 carry qualified eligibility. If the sets intersect in 4 rides, claim input holds 4, not 5 or 7. A claim acknowledgment contributes no settlement or posted amount.

### T123-J

**Unknown reply and replay.** After a durable dispatch allocation, drop the reply and repeat by original operation ID. Recover exactly one qualified allocation without rerunning the mutation. Same ID with modified fields conflicts; same receipt in a different Book fails scope. Sync acceptance is not proof of dispatch.
