# Ownership

This file owns waste reference for costing.

Exact owner placement: `src/waste_costing/waste_reference.rs`, pinned master line 1700.

# Does not own

This file does not own physical production, inventory mutation, payment execution or ledger posting.

# Invariants

Planned module, absent at the pin. COSTING-DESIGN.md line 1700 specifies src/waste_costing/waste_reference.rs.

Required behavior: Use canonical waste lot reference and independently witnessed disposition.

A waste-lot reference is immutable across classification changes and independently binds location, scope and disposition revision, without carrying physical handling instructions.

# Integration

```text
authorized WIP, cost or resource evidence
   ↓
waste reference for costing
   ↓
authorized costing, reporting or Accounting consumer
```

# Scalability

No semantic limit is imposed on qualified records, native amounts or revisions. Use configurable budgets and stable cursors.

# Determinism

Freeze exact party, scope, source cut, currency and revisions. Equivalent replay cannot change monetary allocation.

# Resource safety

Use Safe Rust. Bound resource use, resume verified checkpoints and release transient state on cancellation.

# Errors

Distinguish invalid, unauthorized, partial, incomplete, conflicting and unknown outcomes. Never report unverified effects.

# Serialization

Use versioned exact native values and canonical scope, evidence and revision links. Minimize disclosed information.

# Testing

File-specific proposed acceptance (NotRun): Restore a record for waste lot W1 revision R3. Send same label/amount with W2 revision R3 and reject substitution while preserving prior qualified W1 evidence.

Shared scoped acceptance context: [R](../../COSTING-ACCEPTANCE-149.md#r) (NotRun).

Original acceptance context: MC86-12 (NotRun): Observe hypothetical USD 12 scrap value but no verified recovery. Expected: Keep estimate and physical scrap separate; no recognized recovery, inventory or posted entry inferred. MC86-13 (NotRun): Restore matching costs but swap input lot versus finished output links. Expected: Refuse activation and preserve prior histories and staged differing relations.


---



### Revision 86: waste reference for costing

**Planned; NotRun.** See [COSTING-DESIGN.md](../../COSTING-DESIGN.md), pinned blob `a91c32e910eeebd9a56ed956e871eddd52e566ef`, line 1700.

Use canonical waste lot reference and independently witnessed disposition.

Acceptance: MC86-12 (NotRun): Observe hypothetical USD 12 scrap value but no verified recovery. Expected: Keep estimate and physical scrap separate; no recognized recovery, inventory or posted entry inferred. MC86-13 (NotRun): Restore matching costs but swap input lot versus finished output links. Expected: Refuse activation and preserve prior histories and staged differing relations.
