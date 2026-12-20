<!-- Dated department-to-dimension link; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify authorized mapping by transaction effective time.

# Does not own

This file does not own changing accounting journal amounts.

# Invariants

One department can map differently before/after date; historical postings remain as recorded.

# Integration

~~~text
Authorized dated mapping and scoped accounting reference
   ↓
Dated department-to-dimension link
   ↓
Financial attribution query
~~~

# Scalability

Index dated approvals per department.

# Determinism

Freeze effective cut and dimension edition.

# Resource safety

Unknown mapping blocks new requests.

# Errors

DimensionMappingMissing.

# Serialization

Retain earlier and later mapping references with dates.

# Testing

**Proposed; NotRun.** Check two dates have independent valid dimension refs.
