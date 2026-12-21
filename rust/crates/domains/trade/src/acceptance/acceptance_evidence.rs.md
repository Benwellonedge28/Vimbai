<!-- Qualify acceptance proof; planned design only, no implementation claimed. -->

# Ownership

This file owns Verify issuer scope, document identity and exact line.

# Does not own

This file does not own Document signature mechanism or owner authority.

# Invariants

Matching value does not establish evidence lineage

# Integration

~~~text
Document and buyer owners
   ↓
Qualify acceptance proof
   ↓
Trade acceptance correlation
~~~

# Scalability

Fetch scoped references only

# Determinism

Revision-pinned evidence joins

# Resource safety

Do not copy restricted document bodies

# Errors

Ambiguous link stays unqualified

# Serialization

Document proof ID and signed scope

# Testing

**Proposed; NotRun.** Equal amount from other Book cannot qualify
