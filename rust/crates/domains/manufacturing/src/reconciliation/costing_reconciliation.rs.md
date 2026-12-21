<!-- Comparison of cost line receipt and published aggregate cut; planned design only, no implementation claimed. -->

# Ownership

This file owns comparison of cost line receipt and published aggregate cut.

# Does not own

This file does not own financial posting, physical procedures or unrelated owner effects.

# Invariants

Do not promote an outdated aggregate into qualified total.

# Integration

~~~text
Qualified manufacturing evidence for costing reconciliation
   ↓
Comparison of cost line receipt and published aggregate cut
   ↓
Scoped reconciliation reader
~~~

# Scalability

Read the scoped costing reconciliation references by stable identity in bounded batches.

# Determinism

Freeze the scoped native IDs and version governing costing reconciliation and preserve the original cut.

# Resource safety

Refuse missing scope before adding or exposing costing reconciliation evidence.

# Errors

MissingCostingReconciliationEvidence, ScopeMismatch.

# Serialization

Encode comparison of cost line receipt and published aggregate cut with distinct owner identity and cut references.

# Testing

**Proposed; NotRun.** Aggregate refresh changes total state but not posting.
