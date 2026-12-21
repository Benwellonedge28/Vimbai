<!-- Registered review capability; planned design only, no implementation claimed. -->

# Ownership

This file owns validate admitted internal review node capability.

# Does not own

This file does not own executing definition payloads.

# Invariants

Unknown capability invalidates graph before any task dispatch.

# Integration

~~~text
Scoped registry and graph revision
   ↓
Registered review capability
   ↓
Review compiler
~~~

# Scalability

Read bounded graph partitions.

# Determinism

Freeze registry edition during compile.

# Resource safety

Do not load unsupported executable content.

# Errors

CapabilityUnknown, DefinitionInvalid.

# Serialization

Persist registry ref and typed invalid reason.

# Testing

**Proposed; NotRun.** One unsupported node yields invalid graph and no dispatch.
