<!-- Separate service and financial readback; planned design only, no implementation claimed. -->

# Ownership

This file owns present recognized revenue alongside, not merged with service metrics.

# Does not own

This file does not own making financial recognition or paying amounts.

# Invariants

Seven approved services and USD50 recognized remain distinct; no posted receipt means posted unknown.

# Integration

~~~text
Qualified service and independent Accounting refs
   ↓
Separate service and financial readback
   ↓
Dashboard
~~~

# Scalability

Page each fact type with own coverage.

# Determinism

Pin comparable cut and exact currencies.

# Resource safety

No double counting across multiple centre views.

# Errors

PostingUnverified, CoverageGap.

# Serialization

Return each measure and its qualified receipt type.

# Testing

**Proposed; NotRun.** Service 7 and USD50 do not imply twice USD50 or posting.
