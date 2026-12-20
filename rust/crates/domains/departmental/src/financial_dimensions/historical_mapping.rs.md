<!-- Historical dimension identity mapping; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve original department financial attribution.

# Does not own

This file does not own transferring records or postings.

# Invariants

Equal totals and same-name departments do not justify receipt reassignment.

# Integration

~~~text
Legacy scoped identities and classification crosswalk
   ↓
Historical dimension identity mapping
   ↓
Migration verification
~~~

# Scalability

Stream original-to-target pairs.

# Determinism

Pin original identity and crosswalk revision.

# Resource safety

Block activation on misattached receipts.

# Errors

ScopeMappingConflict.

# Serialization

Keep source/target refs and qualified receipt scope.

# Testing

**Proposed; NotRun.** Switch same-named department while holding total; migration blocked.
