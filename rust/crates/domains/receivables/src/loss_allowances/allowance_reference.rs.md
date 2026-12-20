<!-- Allowance and exposure distinction; planned design only, no implementation claimed. -->

# Ownership

This file owns binding qualified allowance evidence to gross exposure.

# Does not own

This file does not own setting impairment policy or recognizing cash.

# Invariants

Gross, allowance and recovery retain separate bases. A recovery must reference its original written-off item under qualified evidence.

# Integration

~~~text
Allowance proof and scoped item
   ↓
Allowance and exposure distinction
   ↓
Exposure review
~~~

# Scalability

Page by item and period.

# Determinism

Freeze amount basis and evidence edition.

# Resource safety

Preserve unchanged original exposure records.

# Errors

WrongItem, MissingAuthority and UnmatchedRecovery differ.

# Serialization

Store exact gross and allowance plus separate evidence refs.

# Testing

**Proposed; NotRun.** USD20 allowance against USD100 gross proves neither cash nor write-off.
