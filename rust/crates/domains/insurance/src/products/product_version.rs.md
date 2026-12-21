<!-- Freeze quoted product edition; planned design only, no implementation claimed. -->

# Ownership

This file owns freeze quoted product edition from ProductVersion and QuoteId.

# Does not own

This file does not own external adjudication, payroll, cash execution, or Ledger posting.

# Invariants

Repricing creates a successor but never mutates existing quote

# Integration

~~~text
Scoped ProductVersion and QuoteId
   ↓
Freeze quoted product edition
   ↓
Quote readers
~~~

# Scalability

Page scoped product version records against a fixed evidence cut; stop explicitly at request budgets.

# Determinism

Use canonical scoped identities and frozen evidence revisions; original cut is reproducible.

# Resource safety

Check tenant and Book before reading dependent records; expose only evidence needed by quote readers.

# Errors

UnqualifiedEvidence keeps the original product version state unchanged.

# Serialization

Versioned scope, ProductVersion and QuoteId, evidence cut, and outcome status; preserve explicit absent and unknown.

# Testing

**Proposed; NotRun.** A newer rate leaves original USD100 visible.
