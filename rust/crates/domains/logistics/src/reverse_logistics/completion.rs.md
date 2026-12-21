# Ownership

This file owns qualified returns close.

Exact repository placement verified against pinned master line 1648; planned design only, not implementation evidence.

# Does not own

This file does not own independent inventory, custody, authorization or financial action outside the stated lane.

# Invariants

Revision 63 source observation at 2187ba166dcc (blob 05a83b31aa9815e329dd4942e877dbdf2506b795): Planned module named on line 1648 of the pinned master; no implementation at this path.
Proposed qualified behavior: Confirm destination receipt for exact portion and preserve unresolved remainder rather than inferring all advertised units returned.

Reconciliation rule: Retain accepted return evidence and distinguish declared completion from independently confirmed receipt.

# Integration

```text
authorized shipment, custody or receipt evidence
   ↓
qualified returns close
   ↓
qualified transport, stock or commercial consumers
```

# Scalability

No semantic limit is imposed on eligible shipments, legs or records. Use explicit resource budgets and resumable continuations.

# Determinism

Pin stable identity, authority/version and actual temporal basis.

# Resource safety

Use Safe Rust, bounded buffers, checked units and cancellation.

# Errors

Distinguish refused, ambiguous, incomplete, stale and unknown outcomes.

# Serialization

Encode scoped consignment/leg, quantities, condition and cut, independent evidence kind, exact source version and owner receipt.

# Testing

File-specific proposed acceptance (NotRun): A stationery return is marked completed for five packs but receipt supports four; show discrepancy without changing stock.

Proposed acceptance IDs DLX10, DLX13 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

**Planned file contract; NotRun.** src/reverse_logistics/completion.rs is named in **rust/crates/domains/logistics/LOGISTICS-DESIGN.md**, line 1648. No Rust implementation exists at the pinned path.
