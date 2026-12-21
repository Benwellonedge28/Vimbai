# Ownership

This file owns the Transport Rev126 acceptance fixtures, case qualifications and implementation gates.

# Does not own

This file does not own safety authority, operational control, deployment approval, legal interpretation or posting.

# Invariants

Transport is design-only at `2187ba166dcc30a77bdfd54f24547caff9a3f0cb`. A receipt must be scoped by emitter, operation, kind, payload revision and processing outcome. No optimistic display status constitutes proof.

# Integration

```text
synthetic civilian operator, network and demand fixtures
   ↓
Transport authority and recovery acceptance suite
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

T126-B: eight offered, six accepted, one refused and one unanswered; retain old custody for latter two despite ACK.

Pinned owner: `rust/crates/domains/transport/TRANSPORT-DESIGN.md`. This suite does not assert that a crate is active at this path. Use only isolated synthetic fixtures. The original named cases are preserved and remain **NotRun**. Static checks do not qualify implementation.

All ten acceptance fixtures are **NotRun**. Pinned Assets, Workflow, Budgeting and Costing test results qualify only their own implementations. Pinned Offline Sync accepted counts and sequence are replication evidence only. The current Events RabbitMQ consumer sets no_ack on delivery; receipt or delivery does not prove Transport mutation.

### T126-A

**Stale writer at commit.** Begin assignment in epoch 7, promote qualified writer to epoch 8 and deliver a buffered epoch 7 write. Reject stale commit without allocating anything. A current approval is bound to exact vehicle, Book and plan revision; changed input must be re-evaluated.

### T126-B

**Partial cross-operator result.** Release offer for eight cargo units: remote carrier accepts six, rejects one and provides no outcome for one. Preserve prior current custody for the two unaccepted units. Do not treat an integration acknowledgment or commercial settlement status as custody authority.

### T126-C

**Committed event versus delivery.** Commit one reservation, restart before outbox send, and replay delivery. Exactly one business reservation exists and consumers deduplicate by committed event ID. A publisher acknowledgment proves neither consumer action nor posted revenue.

### T126-D

**Offline replay after revocation.** Queue provisional freight handover/ticket action, revoke the device grant before it reconnects, then sync and replay. Preserve locally authorized history according to policy, reject unqualified mutation, and do not mark accepted business action. For a different operation with a lost reply after durable effect, recover original operation outcome without duplicating it.

### T126-E

**Restore and private publication.** Stage source with matching row counts but mismatched custody and participant references. Block activation until resolved. A separately approved export uses a frozen watermark and only authorized fields; revoke the recipient before resumption and deny further output without exposing rows.

### T126-F

**Funds and operations remain independent.** A USD 20 expected fare has USD 12 independently evidenced cash collection, USD 8 remittance evidence, and no posting. Preserve unpaid/unknown basis by responsible authority, report USD 4 collection-remittance gap at that cutoff, and do not report USD 20 or USD 8 posted.

### T126-G

**Atomic resource write.** Claim last eligible reservation twice through simultaneous writes at same revision. One reservation and one receipt persist; the loser has conflict and no event. Verify crash before commit leaves no effect and crash after commit allows original-ID resolution.

### T126-H

**Advisory result and capability.** Inject absent provider and newer unknown mandatory schema. Report Unsupported/Unavailable separately; a lower-cost but unqualified recommendation never changes routing, availability or assignment.

### T126-I

**Stable scoped pagination.** Read first page with pinned watermark, then write later event. Same cursor yields only original eligible records, with no leak of other tenant counts; after revocation it fails rather than returning historical protected data.

### T126-J

**Bulk or streaming interruption.** Process batch with one accepted, one rejected and one unknown item; cancel and resume by original item IDs. Do not replay accepted item or mark batch complete while unresolved. Apply bounded outstanding work without adding a business record limit.
