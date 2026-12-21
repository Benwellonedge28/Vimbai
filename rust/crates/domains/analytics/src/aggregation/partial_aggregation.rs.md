<!-- Completeness-gated aggregates; planned design only, no implementation claimed. -->

# Ownership

This file owns identifying partial coverage and reporting typed outcome.

# Does not own

This file does not own ingestion or financial certification.

# Invariants

NotRun, Empty, Partial and VerifiedZero are distinct; a missing observation never becomes zero.

# Integration

~~~text
Scoped observations and expected set
   ↓
Completeness-gated aggregates
   ↓
Analytics view
~~~

# Scalability

Stream within a caller budget.

# Determinism

Freeze cutoff, coverage and inputs.

# Resource safety

Do not disclose inaccessible partition IDs.

# Errors

IncompleteCoverage differs from Cancelled.

# Serialization

Serialize outcome and permitted evidence refs.

# Testing

**Proposed; NotRun.** Nine of ten zero observations are partial; ten qualified zeroes verify zero.
