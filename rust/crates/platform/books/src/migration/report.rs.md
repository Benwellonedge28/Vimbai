<!-- Migration discrepancy report; planned design only, no implementation claimed. -->

# Ownership

This file owns migration discrepancy report for a named administrative cut.

# Does not own

This file does not own provider execution, protected data exposure, activation authority or payment.

# Invariants

Distinguish all six launch profiles and unmapped legacy without auto-classification.

# Integration

~~~text
Qualified books inventory or administrative evidence
   ↓
Migration discrepancy report
   ↓
Scoped auditor, registry or read-model consumer
~~~

# Scalability

Read bounded pages of scoped report records using stable IDs.

# Determinism

Pin original owner identity, approved edition and cut when repeating migration discrepancy report.

# Resource safety

Keep unresolved evidence out of qualification without overwriting or leaking original records.

# Errors

IncompleteReportEvidence, ScopeMismatch.

# Serialization

Encode scope, version, typed status and cut independently from projected labels.

# Testing

**Proposed; NotRun.** Synthetic: Distinguish all six launch profiles and unmapped legacy without auto-classification. No external or owner state changes.

## As built, 2027-01-02

Built in `report.rs`. Tested by `unmapped_tiers_are_counted_apart`.
