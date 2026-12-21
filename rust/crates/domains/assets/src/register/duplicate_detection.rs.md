<!-- Surface possible asset duplicates without merging; planned design only, no implementation claimed. -->

# Ownership

This file owns candidate duplicate observations for register intake.

# Does not own

This file does not own record merge or ownership determination.

# Invariants

Shared serial is a hint; classify possible duplicate only and require scoped review

# Integration

~~~text
Asset import
   ↓
Surface possible asset duplicates without merging
   ↓
Asset administrator
~~~

# Scalability

Use indexed normalized vendor/serial hints with bounded candidate pages

# Determinism

Canonical matching scheme and sorted candidate IDs

# Resource safety

Do not persist unauthorized matches as relationships

# Errors

AmbiguousIdentity prevents auto-merge

# Serialization

Candidate IDs and classification revision

# Testing

**Proposed; NotRun.** Leased and owned same serial remain separate; duplicate hint triggers review only.
