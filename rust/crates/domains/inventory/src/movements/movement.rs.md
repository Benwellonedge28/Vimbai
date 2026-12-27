# movements/movement.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Stock that came in or went out, with what was said and what it was in the unit of the stock. It is never changed.

| Rule | Where it is tested |
| --- | --- |
| Bought in cartons and sold one by one, and never more than there is | `bought_in_cartons_and_sold_one_by_one` |
| Many people cannot sell the same item | `many_people_cannot_sell_the_same_item` |
| A movement with a reference that is sent twice is recorded once | `a_movement_sent_twice_is_recorded_once` |
| What makes no sense is refused | `what_makes_no_sense_is_refused` |
| Thirds are never lost | `thirds_of_a_kilogram_are_never_lost` |
| The same over HTTP | `rust/apps/api-server/tests/inventory_units_http.rs` |

# Ownership

This file owns immutable operational movement fact.

Exact planned location: [pinned master](../../INVENTORY-DESIGN.md) line 668; design only, not implementation or execution evidence.

# Does not own

This file does not own effects or source facts outside its lane; no observation alone confirms title, payment or accounting.

# Invariants

Revision 61 source observation at 2187ba166dcc (blob 93104efb1ca784effd85c28ae0f28ac6eb5c5ebc): Planned module named on line 668 of the pinned master; no implementation at this path.
Proposed qualified behavior: Commit scoped source/destination, exact quantity, type and authority; no debit-credit ledger implementation.

Reconciliation rule: A movement descriptor binds item, scope and original identity independently from a received commitment receipt.

# Integration

```text
authorized scoped stock and receipt evidence
   ↓
immutable operational movement fact
   ↓
qualified movement, custody or reporting consumers
```

# Scalability

No semantic limit is imposed on qualified stock positions or history. Apply explicit budgets and never silently truncate.

# Determinism

Pin stable identity, version, eligibility, units and ordering.

# Resource safety

Use Safe Rust, exact checked quantities, bounded reads and scoped cancellation.

# Errors

Distinguish invalid, incomplete, unauthorized, conflict and unknown outcome.

# Serialization

Encode scoped item/location/owner and source identity, exact units and cut; keep physical, commercial and financial effect classes distinct.

# Testing

Historical named case `STX03` (NotRun), verified [catalogue](../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1322.

File-specific proposed acceptance (NotRun): Synthetic M1 exists with no independent commitment; record pending M1, not a confirmed movement.

Proposed acceptance IDs STX03, STX04 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

**Planned file contract; NotRun.** Source path from the master: **rust/crates/domains/inventory/INVENTORY-DESIGN.md**, line 668. No Rust implementation exists at the pinned path.
