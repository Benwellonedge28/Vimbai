<!-- Separate historical status from qualified status; planned design only, no implementation claimed. -->

# Ownership

This file owns project legacy Complete without claiming apply.

# Does not own

This file does not own executing or retrying legacy run.

# Invariants

Without adapter receipt Complete remains historical and new outcome unqualified.

# Integration

~~~text
Stored legacy run and optional owner receipt
   ↓
Separate historical status from qualified status
   ↓
Review dashboard
~~~

# Scalability

Read legacy and current profiles separately.

# Determinism

Bind status interpretation edition.

# Resource safety

Do not use counts as proof.

# Errors

LegacyUnqualified, EvidenceMissing.

# Serialization

Store label and qualification independently.

# Testing

**Proposed; NotRun.** Complete row with no receipt remains unqualified.
