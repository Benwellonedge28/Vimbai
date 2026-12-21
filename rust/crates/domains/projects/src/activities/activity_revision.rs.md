<!-- Activity revision scope; planned design only, no implementation claimed. -->

# Ownership

This file owns retain new activity editions without overwriting qualification.

# Does not own

This file does not own accepting work at reported 100%.

# Invariants

Revised activity doesn't inherit previous mandatory checklist evidence without verified applicability.

# Integration

~~~text
Versioned activity and checklist receipts
   ↓
Activity revision scope
   ↓
Activity validation
~~~

# Scalability

Read covered revisions by activity.

# Determinism

Pin exact edition and predecessor.

# Resource safety

No accepted flag on missing mandatory proof.

# Errors

ChecklistPending, RevisionMismatch.

# Serialization

Store original and amended references.

# Testing

**Proposed; NotRun.** 100% after revision remains submitted only without qualified evidence.
