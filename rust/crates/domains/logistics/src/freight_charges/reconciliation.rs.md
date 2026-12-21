<!-- Logistics reconciliation contract; planned design only, no implementation claimed. -->

# Ownership

This file owns freight quantity and currency agreement.

# Does not own

This file does not own independent inventory, custody, authorization or financial action outside the stated lane; no equipment control, hazardous procedures, direct financial posting, external filing or external dispatch.

# Invariants

Preserve this isolated record and its scoped provenance. Compare admissible distinct charges against allocated totals in comparable native currency.

# Integration

~~~text
authorized shipment, custody or receipt evidence
   ↓
Logistics reconciliation contract
   ↓
qualified transport, stock or commercial consumers
~~~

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

**Proposed; NotRun.** LT83-08 (NotRun): Receive three accepted line costs USD 70 goods, USD 10 freight and USD 5 verified handling, with duty unknown. Expected: Show known subtotal USD 85 and incomplete duty; no final landed cost. LT83-09 (NotRun): Allocate USD 12 freight exactly over three eligible lines with one prior duplicate receipt. Expected: Admit source charge once and conserve USD 12 under declared allocation method. Module-specific check: reconciliation evidence preserves source edition and completeness; replay does not authorize a physical action.
