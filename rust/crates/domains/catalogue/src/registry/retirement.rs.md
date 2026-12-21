<!-- Catalogue contract: retirement; planned design only, no implementation claimed. -->

# Ownership

This file owns Retire definition at explicit cut.

# Does not own

This file does not own Deleting prior quote evidence.

# Invariants

Historical identity remains resolvable after retirement

# Integration

~~~text
Authorized lifecycle decision
   ↓
Catalogue contract: retirement
   ↓
Catalogue edition lookup
~~~

# Scalability

Append lifecycle record only

# Determinism

Pinned cut differentiates new and historical use

# Resource safety

Prevent direct deletions in retirement path

# Errors

In-use retirement policy conflict

# Serialization

Retirement event and effective date

# Testing

**Proposed; NotRun.** Find older quote even after item retired
