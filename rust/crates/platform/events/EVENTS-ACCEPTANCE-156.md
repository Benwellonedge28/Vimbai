# Ownership

This file owns acceptance for 961 new Events file contracts at `2187ba166dcc30a77bdfd54f24547caff9a3f0cb` and compatibility with existing implementations.

# Does not own

This file does not own source business mutations, Accounting recognition, Ledger commitment, settlement, identity grants or the independent consumer effect. Transport evidence cannot change those states.

# Invariants

Preserve current [store-first publish](src/events.rs) and immutable attempts. [Broker](src/broker.rs) is relay, and broker failure does not erase an already stored event. [Realtime](src/realtime.rs) and [Sockets](src/sockets.rs) maintain live-session semantics; an in-memory delivered count and deduplication window do not qualify a durable consumer effect or complete history. Introduce qualified scoped checkpoints and independent owner receipts without converting legacy counters into business truth.

- `src/broker/mod.rs` (planned; not in the current draft) overlaps [broker.rs](src/broker.rs). Keep the flat root active, add children first, and move that root only with public compatibility verified.
- `src/events/mod.rs` (planned; not in the current draft) overlaps [events.rs](src/events.rs). Keep the flat root active, add children first, and move that root only with public compatibility verified.
- `src/realtime/mod.rs` (planned; not in the current draft) overlaps [realtime.rs](src/realtime.rs). Keep the flat root active, add children first, and move that root only with public compatibility verified.
- `src/sockets/mod.rs` (planned; not in the current draft) overlaps [sockets.rs](src/sockets.rs). Keep the flat root active, add children first, and move that root only with public compatibility verified.

# Integration

```text
repository-pinned owner references and isolated synthetic fixtures
   ↓
Events qualification and recovery
   ↓
authorized readers and independently qualified delivery evidence
```

Implement explicit typed owner interfaces and receipt requirements first, then durable effect qualification, read projections, compatibility and cutover.

# Scalability

No semantic limit is imposed on legitimate records. Exercise 501+ authorized fixture entries with scoped budgets and preserve per-recipient and per-edition evidence.

# Determinism

Freeze source snapshots, scoped identities, exact amounts, policy editions and original operations. Run fail-and-retry cases with expected receipts and cutoffs.

# Resource safety

Use safe Rust and isolated fixture systems. Use no actual recipients, mail, webhooks, external contacts, regulatory submissions or financial effects.

# Errors

Record Pass, Fail, Blocked and NotRun per fixture and backend. Existing tests and structural verification do not qualify new controls.

# Serialization

Fixture evidence carries version, owner source, scoped reference, currency/unit, exact amounts, status and qualifying receipt.

# Testing

## Handoff qualification

Use an in-process event store and fake receiver with independent durable and transport evidence. A same-scope replay admits one record; broker acceptance is not application. Delivery order 7, 9, 8 cannot advance a contiguous checkpoint through 9 before 8 qualifies. All named cases below are proposed and remain NotRun; existing Rust or API behavior does not constitute qualification. Execute them only in isolated synthetic fixtures.

## A

**NotRun.** Same event is submitted twice with identical scoped identity/payload; one durable record. Replacing the payload under the same ID returns conflict; scope disagreement blocks admission without a broadcast.

## B

**NotRun.** Commit an event and lose the publish reply before relay. Read by original identity to recover one event and its pending dispatch. No duplicate publication; a broker outage is separate from durable acceptance.

## C

**NotRun.** Transport accepts a synthetic attempt but the consumer cannot apply it. Report transport acceptance only. Retry under original delivery identity and recheck scope; do not infer business completion.

## D

**NotRun.** Consumer commits effect for event 7 but loses ACK. Redelivery resolves exact receipt and advances qualified checkpoint once. Event 9 arriving before 8 cannot certify contiguous coverage through 9.

## E

**NotRun.** A client reconnects after a queue gap. Authorized catch-up reproduces retained events once from original cursor; revoked scope cannot resume or learn result existence.

## F

**NotRun.** Cancel after durable dispatch intent but before receiving an attempt result. Resume only under the current writer fence and original identity; disallow duplicate sends and report unverifiable delivery as unknown.

## G

**NotRun.** A ledger candidate event and a separately verified posting receipt share an operation; only the latter qualifies Posted. Cross-Book fanout requires explicit scoped audience approval.

## H

**NotRun.** A once-authorized subscription is revoked while buffered. The next read reveals no protected payload or existence. An unrecognized filter returns typed failure rather than broadening the audience.

## J

**NotRun.** An export with a correctly encoded event but a missing referenced checkpoint cannot qualify full recovery. A preserved legacy status still displays under legacy semantics; no live message is emitted.
