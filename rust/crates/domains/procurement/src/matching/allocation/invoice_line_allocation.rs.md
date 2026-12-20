<!-- Bind named invoice line to exact accepted evidence slices; planned design only, no implementation claimed. -->

# Ownership

This file owns Bind named invoice line to exact accepted evidence slices.

# Does not own

This file does not own Supplier messaging, award issue, material movements, payment execution or Ledger effects.

# Invariants

Match exact scoped evidence first; reject amount, quantity or identity substitution and never infer a credit. USD25 bill can support only 22.50 qualified.

# Integration

~~~text
Qualified scoped invoice line allocation source and exact declared references
   ↓
Bind named invoice line to exact accepted evidence slices
   ↓
procurement matching review and audit
~~~

# Scalability

Index scoped invoice line allocation records by version and enforce bounded work within pinned cuts

# Determinism

Use fixed owner evidence editions and exact values when correlating invoice line allocation

# Resource safety

Verify live grant before invoice line allocation refs are retrieved and preserve Safe Rust

# Errors

Unknown or mismatched invoice line allocation keeps an explicit unresolved state

# Serialization

Typed scoped original ID, source revision and invoice line allocation result distinct from qualified owner effects

# Testing

**Proposed; NotRun.** USD25 bill can support only 22.50 qualified
