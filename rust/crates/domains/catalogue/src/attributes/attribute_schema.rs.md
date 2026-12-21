<!-- Catalogue contract: attribute schema; planned design only, no implementation claimed. -->

# Ownership

This file owns Bind schema revision to import staging.

# Does not own

This file does not own Source issuer ownership.

# Invariants

Same number of records with changed vendor pointers fails schema migration lineage check

# Integration

~~~text
Approved schema and incoming staging rows
   ↓
Catalogue contract: attribute schema
   ↓
Importer
~~~

# Scalability

Page verification before activation

# Determinism

Pin schema plus original exact input identities

# Resource safety

No silent schema upcast

# Errors

Incompatible or incomplete batch stays staged

# Serialization

Schema rev and source set digest

# Testing

**Proposed; NotRun.** Swapped source links refuse while active prior stays intact
