<!-- Finance counterparty binding; planned design only, no implementation claimed. -->

# Ownership

This file owns matching the authoritative scoped counterparty of an imported arrangement.

# Does not own

This file does not own customer identity issuance or settlement.

# Invariants

An equal display nickname cannot replace the original scoped reference. Explicit crosswalk evidence is required for changed identifiers.

# Integration

~~~text
Imported plan and qualified owner directory
   ↓
Finance counterparty binding
   ↓
Arrangement review
~~~

# Scalability

Index by scoped source key and page competing mappings.

# Determinism

Pin source and target editions.

# Resource safety

Do not resolve or reveal other Books’ names.

# Errors

WrongBook, UnknownOwner and AmbiguousMapping differ.

# Serialization

Store both authorized identifiers, scope and mapping evidence.

# Testing

**Proposed; NotRun.** Two Books share nickname; wrong original ID blocks mapping.
