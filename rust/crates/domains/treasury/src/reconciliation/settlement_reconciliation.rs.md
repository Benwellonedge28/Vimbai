<!-- Distinguish observed settlement and internal record; planned design only, no implementation claimed. -->

# Ownership

This file owns Reconciled evidence link.

# Does not own

This file does not own Executing external settlement.

# Invariants

Only qualified owner proof updates observation linkage. Lost reply resolves original operation without transfer.

# Integration

~~~text
Observed settlement and internal record
   ↓
Distinguish observed settlement and internal record
   ↓
Treasury review
~~~

# Scalability

Page intake IDs.

# Determinism

Pin exact link revision.

# Resource safety

No provider side effect.

# Errors

SettlementUnverified.

# Serialization

Source row and receipt ids.

# Testing

**Proposed; NotRun.** Internal recorded operation never sends funds, even on retry.
