<!-- Exact standards edition crosswalk; planned design only, no implementation claimed. -->

# Ownership

This file owns version-scoped mapping of source and target requirement IDs.

# Does not own

This file does not own certifying regulatory conformance or approving submissions.

# Invariants

Pin both editions; matched labels alone cannot prove correspondence or complete coverage.

# Integration

~~~text
Approved source/target requirement descriptors
   ↓
Exact standards edition crosswalk
   ↓
Mapping coverage reviewer
~~~

# Scalability

Stream scoped links and retain missing refs.

# Determinism

Freeze crosswalk version and recognized relation kind.

# Resource safety

Keep nonredistributable content out of portable index.

# Errors

WrongEdition, AmbiguousLink and Unmapped differ.

# Serialization

Record stable source/target refs and scoped mapping evidence.

# Testing

**Proposed; NotRun.** 8 valid mappings and 2 lacking target require qualified incomplete result.
