# conversion/evidence/reproducibility.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page: it would hold nothing of its own. A record keeps the figure as it was given and `reference` of its unit, with editions; see `derived/compound_unit.rs`. The conversion can be repeated from them at any time.

<!-- Replaying a historical units calculation; planned design only, no implementation claimed. -->

# Ownership

This file owns recovering exact policy, route and context from pinned conversion evidence.

# Does not own

This file does not own activating a new snapshot or choosing different current factors.

# Invariants

Replay requires original recorded snapshot. New activation never changes previously qualified result or source document.

# Integration

~~~text
Frozen operation and unit snapshot evidence
   ↓
Replaying a historical units calculation
   ↓
Historical conversion reader
~~~

# Scalability

Resolve exact refs in bounded stores.

# Determinism

Retain factor and calculation version for identical replay.

# Resource safety

Do not substitute current data when old evidence is inaccessible.

# Errors

PinnedSnapshotMissing and ReplayMismatch differ.

# Serialization

Store input/output exact values, declared edition, context and factor IDs.

# Testing

**Proposed; NotRun.** Activate corrected S2 and replay authorized S1; reproduce original output without changes.
