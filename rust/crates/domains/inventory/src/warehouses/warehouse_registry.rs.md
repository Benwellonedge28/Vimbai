<!-- Warehouse registry; planned design only, no implementation claimed. -->

# Ownership

This file owns stable warehouse lookup and current label references.

# Does not own

This file does not own historic movement rewrite.

# Invariants

Renaming a warehouse cannot alter its stable key.

# Integration

~~~text
Warehouse administrator
   ↓
Warehouse registry
   ↓
Movement reader
~~~

# Scalability

Page history under a fixed snapshot.

# Determinism

Order by warehouse key, then immutable edition.

# Resource safety

Filter scope before resolving aliases.

# Errors

WarehouseMissing, AliasConflict.

# Serialization

Store scope, ID, label edition and predecessor.

# Testing

**Proposed; NotRun.** Rename W1; prior movement still links same W1 and retains old rendered label.
