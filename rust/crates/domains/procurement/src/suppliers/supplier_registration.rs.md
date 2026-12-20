<!-- Stage vendor registration; planned design only, no implementation claimed. -->

# Ownership

This file owns Stage vendor registration.

# Does not own

This file does not own The authorities behind vendor identity evidence, financial settlement, or ledger posting.

# Invariants

Only one registration per original scoped intent even after power loss

# Integration

~~~text
Vendor identity evidence
   ↓
Stage vendor registration
   ↓
Qualification intake
~~~

# Scalability

Index or page only scoped supplier registration records at the named cut

# Determinism

Pin producer evidence and version; replay the same original identity without an extra effect

# Resource safety

Recheck Book access before loading input detail and keep unknown outcomes read-only

# Errors

Distinguish missing supplier registration evidence, scope rejection and stale version

# Serialization

Exact BookId, source ref and revision with typed status for supplier registration

# Testing

**Proposed; NotRun.** After lost reply recover one original registration
