<!-- Equal-priority rule conflict; planned design only, no implementation claimed. -->

# Ownership

This file owns resolving eligible administrative rules under approved precedence.

# Does not own

This file does not own evaluating source data or enqueuing effects.

# Invariants

Equal rank without tie policy stays unresolved. Stable sort orders explanations only.

# Integration

~~~text
Eligible candidates and policy
   ↓
Equal-priority rule conflict
   ↓
Task planner
~~~

# Scalability

Bound evaluated set; exhaustion is unresolved.

# Determinism

Pin priority policy and candidate IDs.

# Resource safety

Do not surface other scopes.

# Errors

Conflict and EvaluationDeferred differ.

# Serialization

Store scoped candidate refs and precedence edition.

# Testing

**Proposed; NotRun.** Two equal ranks in reordered input produce same conflict and no queued task.
