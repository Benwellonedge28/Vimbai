<!-- Exact scoped current assignment; planned design only, no implementation claimed. -->

# Ownership

This file owns admit only verified dated department/dimension association.

# Does not own

This file does not own altering existing journal or granting authority.

# Invariants

New dated assignment applies only new eligible scope; historical facts don't change.

# Integration

~~~text
Authorized dated mapping and original department identity
   ↓
Exact scoped current assignment
   ↓
Dimension registry
~~~

# Scalability

Index by Book, scope and effective period.

# Determinism

Compare expected revision and exact identity.

# Resource safety

Block unknown mappings before request.

# Errors

DimensionScopeConflict.

# Serialization

Store prior/new assignment interval and approval refs.

# Testing

**Proposed; NotRun.** Assign new date and reject use for old posted event.
