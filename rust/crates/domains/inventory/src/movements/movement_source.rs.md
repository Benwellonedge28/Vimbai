<!-- Movement source reference; planned design only, no implementation claimed. -->

# Ownership

This file owns typed origin reference for intended movement.

# Does not own

This file does not own external transport state.

# Invariants

A source report alone is not an applied Inventory effect.

# Integration

~~~text
Transport observation
   ↓
Movement source reference
   ↓
Inventory command review
~~~

# Scalability

Lookup references independently from stock facts.

# Determinism

Retain original transport source ID.

# Resource safety

Do not emit change based on ACK.

# Errors

SourceUnqualified, WrongOrigin.

# Serialization

Distinguish observed source from qualified movement receipt.

# Testing

**Proposed; NotRun.** A delivered transport event without Inventory receipt leaves stock unchanged.
