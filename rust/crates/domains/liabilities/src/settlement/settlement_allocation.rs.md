<!-- Settlement observation and component application are separate; planned design only, no implementation claimed. -->

# Ownership

This file owns scoped principal/charge application and remainder projection.

# Does not own

This file does not own moving money, proving bank settlement or posting.

# Invariants

Attach original verified receipt to exact authorized components, currency and operation. Receipt alone changes no outstanding value. Preserve principal and fees separately and refuse a repeated or overlapping allocation.

# Integration

~~~text
Independently verified occurrence and approved allocation
   ↓
Settlement observation and component application are separate
   ↓
Liability and Accounting views
~~~

# Scalability

Page applications with coverage.

# Determinism

Freeze original receipt, scope and edition.

# Resource safety

Guard exact consumption; no sending.

# Errors

Unapplied, ScopeMismatch, ApplicationConflict.

# Serialization

Receipt/component IDs, exact eligible and applied amounts/currencies.

# Testing

**Proposed; NotRun.** 1000 principal +70 charges, observed 240: unchanged until applied 200/40 then outstanding 800/30, once.
