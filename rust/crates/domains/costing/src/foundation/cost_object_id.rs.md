<!-- Cost object identity and rename continuity; planned design only, no implementation claimed. -->

# Ownership

This file owns stable scoped attribution identity.

# Does not own

This file does not own source-system name assignment or posting.

# Invariants

Display rename cannot rebind identity; foreign Book equivalent display label cannot resolve.

# Integration

~~~text
Cost object registry
   ↓
Cost object identity and rename continuity
   ↓
Capture and replay
~~~

# Scalability

Scoped indexed lookups; no scan by name for replay.

# Determinism

Pin object ID and original revision in each accepted source.

# Resource safety

Prove scope before returning reference details.

# Errors

WrongScope, UnknownRevision.

# Serialization

Keep opaque object ID separate from display string.

# Testing

**Proposed; NotRun.** Rename after capture; replay original still points at original revision and cross-Book equal label does not bind.
