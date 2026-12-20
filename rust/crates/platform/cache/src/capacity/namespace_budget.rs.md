<!-- Namespace-isolated admission budget; planned design only, no implementation claimed. -->

# Ownership

This file owns scoped accounting of entries and reserved work.

# Does not own

This file does not own durable storage quotas or source eviction.

# Invariants

Charge reservation by namespace and release atomically on cancel; removing copies never deletes source.

# Integration

~~~text
Scoped budget and admission request
   ↓
Namespace-isolated admission budget
   ↓
Cache admission and eviction
~~~

# Scalability

Use configured byte/work budget without fixed item limit.

# Determinism

Apply deterministic reservation counter rules.

# Resource safety

Do not consume another namespace’s budget.

# Errors

BudgetExhausted and ReservationLost differ.

# Serialization

Store namespace, unit counters, policy and reservation state.

# Testing

**Proposed; NotRun.** Saturate one namespace in a 600-item run; another can still load.
