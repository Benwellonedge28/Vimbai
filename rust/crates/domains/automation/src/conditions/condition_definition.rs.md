<!-- Deterministic eligibility definition; planned design only, no implementation claimed. -->

# Ownership

This file owns represent benign rules and expected rank edition.

# Does not own

This file does not own effect dispatch or executing arbitrary logic.

# Invariants

Two equally ranked eligible rules without tie policy preserve conflict even if observations reordered.

# Integration

~~~text
Registered eligibility clauses and frozen rule editions
   ↓
Deterministic eligibility definition
   ↓
Review decision precheck
~~~

# Scalability

Evaluate scoped bounded rule sets.

# Determinism

Deterministic ordering independent of arrival.

# Resource safety

Unsupported clauses fail before any effect.

# Errors

RuleConflict, UnsupportedCondition.

# Serialization

Serialize clause identity, rank and version.

# Testing

**Proposed; NotRun.** Permute conflicting facts and retain same candidate set and no task.
