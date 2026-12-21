<!-- Dependency-qualified plan activation; planned design only, no implementation claimed. -->

# Ownership

This file owns validate live prerequisites for approved version.

# Does not own

This file does not own adopting staffing or payment effects.

# Invariants

A previously approved plan with now-invalid dependency cannot activate under old approval.

# Integration

~~~text
Plan approval and current dependency evidence
   ↓
Dependency-qualified plan activation
   ↓
Plan owner
~~~

# Scalability

Batch scoped dependency checks.

# Determinism

Bind active plan revision and authority cut.

# Resource safety

No writes when dependencies unknown.

# Errors

DependencyStale, EvidenceMissing.

# Serialization

Carry qualified prerequisite set and activation receipt.

# Testing

**Proposed; NotRun.** Invalidate required dependency after approval; reject activation.
