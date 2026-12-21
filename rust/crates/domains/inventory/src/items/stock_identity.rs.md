<!-- Inventory identity; planned design only, no implementation claimed. -->

# Ownership

This file owns stock identity independent of barcode aliases.

# Does not own

This file does not own catalogue master identity.

# Invariants

Same barcode under distinct scoped editions never merges stock keys.

# Integration

~~~text
Catalogue edition reader
   ↓
Inventory identity
   ↓
Stock registry
~~~

# Scalability

Index aliases by Book and catalogue edition.

# Determinism

Normalize neither Unicode labels nor human names into identity.

# Resource safety

Foreign keys fail before lookup of another Book.

# Errors

IdentityAmbiguous, WrongScope.

# Serialization

Store canonical StockId and edition-qualified aliases.

# Testing

**Proposed; NotRun.** Import identical barcode into distinct allowed scopes and preserve two stock IDs.
