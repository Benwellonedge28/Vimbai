# Ownership

This file owns the planned storage responsibility of `src/event_binding/inbox/mod.rs`, identified in the [Database design](../../../DATABASE-DESIGN.md). Persist one inbox outcome per scoped consumer/event identity before reporting processing complete; retry must reconcile stored outcome.

The pinned baseline does not contain this Rust file.

Exact planned placement: [pinned master](../../../DATABASE-DESIGN.md) at source line 2588; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Book membership, document meaning, legal retention policy, financial recognition, authoritative posting rules, event delivery or transfer of money. Consume approved decisions from their owners.

# Invariants

Persist one inbox outcome per scoped consumer/event identity before reporting processing complete; retry must reconcile stored outcome. Intake the applicable `ScopeKey, EventId, EffectId, ConsumerId, ReceiptRef` and live authorization evidence. Validate exact scope and held revision before provider work. No durable result is implied by a queued command, data stream ending or matching count; return only the state supported by observed evidence.

Reconciliation rule: Inbox facade keeps observed event receipt, source identity and independent application outcome separate. Direct child contracts: `inbox_commitment_binding.rs`, `inbox_identity_guard.rs`, `inbox_receipt.rs`, `inbox_record.rs`.

# Integration

```text
Authorized domain event or effects request
   ↓
Database adapter event_binding/inbox/mod
   ↓
Outbox/inbox recovery and event delivery coordinator
```

Provider capabilities are explicit; unsupported isolation, atomic operations or verification cannot be silently weakened to a compatibility path.

# Scalability

No semantic limit is imposed on scoped history. Use stable paging or streaming and configured resource ceilings. Budget exhaustion yields continuation or typed incomplete status; never silently truncate a qualified result.

# Determinism

Pin scope, schema and source generation. Identical admitted inputs have the same logical result irrespective of provider physical order; admit only explicit stable ordering and persist cutoff and logical identity for replay.

# Resource safety

Use safe Rust; release resources on cancellation and bound pages, transaction size, queue work and untrusted field allocations. Publish restore generations only after isolated readback succeeds with an unchanged target condition.

# Errors

Distinguish `UnsupportedAtomicity, OutcomeUnknown or EffectConflict` from malformed input. Denials reveal no unauthorized object fields. Unknown post-submit outcome uses authoritative lookup by original key; report recoverable incomplete stages separately from terminal conflicts.

# Serialization

Use a versioned envelope for applicable `ScopeKey, EventId, EffectId, ConsumerId, ReceiptRef`. Preserve null, absent and zero distinctly, exact Common money, units, scope and immutable revision links. Keep legacy wire representations until a tested compatibility migration.

# Testing

File-specific proposed acceptance (NotRun): Fake event E received but consumer result missing; return received and applied unknown.

Run [DB107-04](../../../DATABASE-CUTOVER-ACCEPTANCE-107.md#db107-04) and a focused positive/negative check for the module rule: Persist one inbox outcome per scoped consumer/event identity before reporting processing complete; retry must reconcile stored outcome. Assert exact objects, effects and revisions rather than count only. New behavior remains NotRun.
