<!-- Subscription filter qualification; planned design only, no implementation claimed. -->

# Ownership

This file owns verifying known filters under the declared schema.

# Does not own

This file does not own granting access or expanding recipient scope.

# Invariants

Unknown operators and missing schema bindings fail typed and cannot widen matches.

# Integration

~~~text
Scoped subscription request and filter definition
   ↓
Subscription filter qualification
   ↓
Subscription admission
~~~

# Scalability

Traverse in a bounded evaluation budget.

# Determinism

Evaluate pinned filter and schema revisions.

# Resource safety

Return no event content, counts or existence on denial.

# Errors

UnsupportedOperator, SchemaMismatch and BudgetExceeded differ.

# Serialization

Store scoped filter and qualified schema references.

# Testing

**Proposed; NotRun.** Revoke a subscriber with buffered events then use an unsupported operator; no events or counts are surfaced.
