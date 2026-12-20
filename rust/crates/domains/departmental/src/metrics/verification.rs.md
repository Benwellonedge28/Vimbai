<!-- Qualified denominator and financial proof gate; planned design only, no implementation claimed. -->

# Ownership

This file owns check comparable exact coverage against metric definition.

# Does not own

This file does not own changing operational state from report.

# Invariants

9/10 claim without approved coverage cannot qualify achieved measure; mixed currency disqualifies Finance input.

# Integration

~~~text
Scoped accepted facts, forecast and denominator definition
   ↓
Qualified denominator and financial proof gate
   ↓
Metrics assurance
~~~

# Scalability

Read required independent proof sets in bounded groups.

# Determinism

Freeze source scope, units and cut.

# Resource safety

Unknown denominator isn't zero; no owner mutation.

# Errors

CoverageIncomplete, DenominatorUndefined.

# Serialization

Retain measure state and qualifying proof refs.

# Testing

**Proposed; NotRun.** Remove half of evidence; coverage incomplete, no other changes.
