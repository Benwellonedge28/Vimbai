<!-- Scoped qualified conflict disposition; planned design only, no implementation claimed. -->

# Ownership

This file owns checking if owner resolution evidence identifies one valid conflicting observation.

# Does not own

This file does not own deciding market truth or releasing a revised quote.

# Invariants

An explicit qualified owner resolution, not arrival order, is needed to close a conflict. Preserve prior competing evidence.

# Integration

~~~text
Scoped conflict and resolution evidence
   ↓
Scoped qualified conflict disposition
   ↓
Market observation qualification
~~~

# Scalability

Inspect matching disputed scope without scanning whole stream.

# Determinism

Pin original conflict and owner decision edition.

# Resource safety

Never overwrite either underlying observation.

# Errors

ResolutionMissing, ScopeMismatch and SupersededDecision differ.

# Serialization

Store conflict, candidate refs, qualified outcome and owner decision separately.

# Testing

**Proposed; NotRun.** Two same-sequence prices without owner disposition cannot qualify; closed conflict retains both originals.
