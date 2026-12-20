<!-- Inventory consumption lineage; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify project-linked consumed stock reference.

# Does not own

This file does not own changing inventory or posting.

# Invariants

Equal quantity with different lot does not support reconciliation and routes a proposal only.

# Integration

~~~text
Inventory owner receipt and original project acceptance
   ↓
Inventory consumption lineage
   ↓
Discrepancy workflow
~~~

# Scalability

Compare exact scoped receipt slices.

# Determinism

Pin lot, unit and quantities.

# Resource safety

Never rewrite either owner source.

# Errors

LotMismatch, QuantityIncomparable.

# Serialization

Preserve both observed references and mismatch reason.

# Testing

**Proposed; NotRun.** Swap lot at same quantity; no accepted match.
