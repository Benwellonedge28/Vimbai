<!-- Report ineligible difference under exact approved tolerance; planned design only, no implementation claimed. -->

# Ownership

This file owns Report ineligible difference under exact approved tolerance.

# Does not own

This file does not own Supplier messaging, award issue, material movements, payment execution or Ledger effects.

# Invariants

Match exact scoped evidence first; reject amount, quantity or identity substitution and never infer a credit. Wrong identity not cured by numerical tolerance.

# Integration

~~~text
Qualified scoped tolerance exceeded source and exact declared references
   ↓
Report ineligible difference under exact approved tolerance
   ↓
procurement matching review and audit
~~~

# Scalability

Index scoped tolerance exceeded records by version and enforce bounded work within pinned cuts

# Determinism

Use fixed owner evidence editions and exact values when correlating tolerance exceeded

# Resource safety

Verify live grant before tolerance exceeded refs are retrieved and preserve Safe Rust

# Errors

Unknown or mismatched tolerance exceeded keeps an explicit unresolved state

# Serialization

Typed scoped original ID, source revision and tolerance exceeded result distinct from qualified owner effects

# Testing

**Proposed; NotRun.** Wrong identity not cured by numerical tolerance
