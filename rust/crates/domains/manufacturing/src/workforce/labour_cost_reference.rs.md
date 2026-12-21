<!-- Time references keep historical editions without deriving pay; planned design only, no implementation claimed. -->

# Ownership

This file owns scoped time and independent Costing/Payroll evidence refs.

# Does not own

This file does not own calculating wage, modifying payroll or posting.

# Invariants

Keep original approved time and accepted correction as dated successors. Historical authorization is not reusable for correction. Capture observed time separately from reviewed edition, compensation projection and actual money.

# Integration

~~~text
Reviewed time and owner cost references
   ↓
Time references keep historical editions without deriving pay
   ↓
Production audit
~~~

# Scalability

Page scoped time editions and successor links.

# Determinism

Freeze opaque worker/work order/edition and cut.

# Resource safety

Minimum private data; require current authority on export.

# Errors

TimeEditionUnqualified, ScopeMismatch, HistoricLinkMissing.

# Serialization

Worker/work IDs, time edition and optional Costing reference.

# Testing

**Proposed; NotRun.** Approved 6h then accepted 7h correction preserves both results; no automatic payroll effect.
