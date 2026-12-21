<!-- Preserve original debtor and invoice scope; planned design only, no implementation claimed. -->

# Ownership

This file owns Typed issued reference.

# Does not own

This file does not own Admitting open item.

# Invariants

Invoice number or name alone cannot map across Books.

# Integration

~~~text
Issued invoice registry
   ↓
Preserve original debtor and invoice scope
   ↓
Receivable admission
~~~

# Scalability

Index stable refs.

# Determinism

Pin issuer and debtor version.

# Resource safety

Reject aliases without proof.

# Errors

ScopeMismatch.

# Serialization

Book, issuer, debtor and invoice.

# Testing

**Proposed; NotRun.** USD100 quote under other Book cannot join.
