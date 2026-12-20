<!-- Validate work context; planned design only, no implementation claimed. -->

# Ownership

This file owns Validate revision and object relation evidence.

# Does not own

This file does not own Asset lifecycle changes.

# Invariants

All references must resolve in current scope before applying updates

# Integration

~~~text
Object registry and Book access
   ↓
Validate work context
   ↓
Work order service
~~~

# Scalability

Use scoped bulk validation

# Determinism

Same expected revision produces stable mismatch result

# Resource safety

No input echoes on rejected access

# Errors

Conflict before mutations

# Serialization

Scope and original op identity

# Testing

**Proposed; NotRun.** Replay original action after stale update returns previous result only
