<!-- Catalogue contract: attribute definition; planned design only, no implementation claimed. -->

# Ownership

This file owns Define typed product attribute keys.

# Does not own

This file does not own Product identity aliases.

# Invariants

Changing an attribute label does not change its key

# Integration

~~~text
Registry and approved field description
   ↓
Catalogue contract: attribute definition
   ↓
Attribute editors
~~~

# Scalability

Cache bounded immutable definitions

# Determinism

Stable type and edition selection

# Resource safety

Scoped field validations before load

# Errors

Unknown type prevents activation

# Serialization

Attribute ID, type tag and schema version

# Testing

**Proposed; NotRun.** Rename attribute while historical offering revision still resolves
