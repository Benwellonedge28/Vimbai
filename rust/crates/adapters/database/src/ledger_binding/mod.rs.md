# Ownership

This file owns the planned storage responsibility of `src/ledger_binding/mod.rs`, identified in the [Database design](../../DATABASE-DESIGN.md). Expose qualified persistence to Ledger Services, keeping recognition in Accounting and posting validity in Ledger Core.

The pinned baseline does not contain this Rust file.

Exact planned placement: [pinned master](../../DATABASE-DESIGN.md) at source line 1481; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Book membership, document meaning, legal retention policy, financial recognition, authoritative posting rules, event delivery or transfer of money. Consume approved decisions from their owners.

# Invariants

Expose qualified persistence to Ledger Services, keeping recognition in Accounting and posting validity in Ledger Core. Intake the applicable `BookScope, EffectId, JournalId, ExpectedRevision, PostingReceiptRef` and live authorization evidence. Validate exact scope and held revision before provider work. No durable result is implied by a queued command, data stream ending or matching count; return only the state supported by observed evidence.

Reconciliation rule: Ledger adapter facade keeps source scope, validation, record persistence and independently observed commitment grades distinct. Direct child contracts: `accounts/mod.rs`, `compatibility/mod.rs`, `corrections/mod.rs`, `integrity/mod.rs`, `journal/mod.rs`, `ledger_commitment_reference.rs`, `ledger_scope.rs`, `ledger_storage_contract.rs`, `validated_posting_binding.rs`.

# Integration

```text
Ledger Core verified admission through Ledger Services
   ↓
Database adapter ledger_binding/mod
   ↓
Ledger Services persistence outcome
```

Provider capabilities are explicit; unsupported isolation, atomic operations or verification cannot be silently weakened to a compatibility path.

# Scalability

No semantic limit is imposed on scoped history. Use stable paging or streaming and configured resource ceilings. Budget exhaustion yields continuation or typed incomplete status; never silently truncate a qualified result.

# Determinism

Pin scope, schema and source generation. Identical admitted inputs have the same logical result irrespective of provider physical order; admit only explicit stable ordering and persist cutoff and logical identity for replay.

# Resource safety

Use safe Rust; release resources on cancellation and bound pages, transaction size, queue work and untrusted field allocations. Publish restore generations only after isolated readback succeeds with an unchanged target condition.

# Errors

Distinguish `UnsupportedReceipt, OutcomeUnknown or ReceiptMismatch` from malformed input. Denials reveal no unauthorized object fields. Unknown post-submit outcome uses authoritative lookup by original key; report recoverable incomplete stages separately from terminal conflicts.

# Serialization

Use a versioned envelope for applicable `BookScope, EffectId, JournalId, ExpectedRevision, PostingReceiptRef`. Preserve null, absent and zero distinctly, exact Common money, units, scope and immutable revision links. Keep legacy wire representations until a tested compatibility migration.

# Testing

File-specific proposed acceptance (NotRun): Synthetic journal validated, entry data visible and commitment absent; report individual facts, no posted claim.

Run [DB107-05](../../DATABASE-CUTOVER-ACCEPTANCE-107.md#db107-05) and a focused positive/negative check for the module rule: Expose qualified persistence to Ledger Services, keeping recognition in Accounting and posting validity in Ledger Core. Assert exact objects, effects and revisions rather than count only. New behavior remains NotRun.
