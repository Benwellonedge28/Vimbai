<!-- Retain batch identity independent of totals; planned design only, no implementation claimed. -->

# Ownership

This file owns retain batch identity independent of totals for PositionKey and original LotId evidence.

# Does not own

This file does not own equipment control, physical procedures, accounting, or Ledger posting.

# Invariants

Scope lot key independently across warehouses

# Integration

~~~text
Scoped PositionKey and original LotId evidence
   ↓
Retain batch identity independent of totals
   ↓
Authorized batch dimension view
~~~

# Scalability

Index by scoped batch dimension key and bounded cursor; keep complete history.

# Determinism

Use exact identity and fixed source revisions for batch dimension.

# Resource safety

Validate Book scope before external joins; retain only authorized evidence.

# Errors

EvidenceMissing or RevisionConflict leaves original authoritative records unchanged.

# Serialization

Book scope, PositionKey and original LotId evidence, observed cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Swapped equal-quantity lots never validate.
