<!-- Versioned zone transition lookup; planned design only, no implementation claimed. -->

# Ownership

This file owns qualified exact offsets within declared transition coverage.

# Does not own

This file does not own choosing a fold/gap policy.

# Invariants

Uncovered instants do not borrow the most recent offset; folds retain qualified candidates.

# Integration

~~~text
Frozen transition data
   ↓
Versioned zone transition lookup
   ↓
Local-time conversion
~~~

# Scalability

Index transitions and page coverage.

# Determinism

Pin edition and exact instant.

# Resource safety

Reject unsorted or conflicting schedules.

# Errors

Uncovered, InvalidData and NoCandidate differ.

# Serialization

Keep zone, dataset edition, coverage and offsets.

# Testing

**Proposed; NotRun.** Synthetic fall 02:30 has two candidates; spring 02:30 has none.
