# registry/snapshots/manifest.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page: it would hold nothing of its own. The number, the day, the identity and what the file was made for are in `updates/update_package.rs`.

<!-- Currency snapshot exact membership; planned design only, no implementation claimed. -->

# Ownership

This file owns binding a snapshot to immutable currency definitions and replacement refs.

# Does not own

This file does not own publishing live rules or retrospectively rewriting history.

# Invariants

Changing the active registry does not change a prior manifest; absent replacement mapping cannot be inferred from names.

# Integration

~~~text
Qualified definitions and source relationships
   ↓
Currency snapshot exact membership
   ↓
Historical registry reader
~~~

# Scalability

Stream scoped definitions and mapping refs.

# Determinism

Freeze membership and recorded/effective bounds.

# Resource safety

Policy-scoped readers cannot gain new namespace access from archived manifest.

# Errors

MissingDefinition and MissingRelationship differ.

# Serialization

Store source editions, manifest identity and coverage states.

# Testing

**Proposed; NotRun.** Activate a successor registry without approved map; historical original remains fixed.
