<!-- Treatment evidence versus operator review; planned design only, no implementation claimed. -->

# Ownership

This file owns linking a qualifying treatment outcome to its risk action.

# Does not own

This file does not own performing treatment or imposing permanent restrictions.

# Invariants

An indicator and operator review are observations. Neither proves treatment success without independent owner evidence.

# Integration

~~~text
Risk action and qualification receipt
   ↓
Treatment evidence versus operator review
   ↓
Treatment status reader
~~~

# Scalability

Index by action and edition.

# Determinism

Freeze original action and authority scope.

# Resource safety

Status projection must not trigger penalties.

# Errors

ReviewedUnresolved and VerifiedOutcome do not collapse.

# Serialization

Record trigger, review and effect references separately.

# Testing

**Proposed; NotRun.** Operator reviews indicator without qualifying proof; treatment stays unresolved and no penalty follows.
