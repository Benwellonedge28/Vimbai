<!-- Admit exact qualified invoice once; planned design only, no implementation claimed. -->

# Ownership

This file owns Open item evidence.

# Does not own

This file does not own Posting journal automatically.

# Invariants

Require issued edition and active scope; repeat identity returns original result.

# Integration

~~~text
Qualified issued invoice
   ↓
Admit exact qualified invoice once
   ↓
Receivable owner
~~~

# Scalability

Index original economic ref.

# Determinism

Pin amount and edition.

# Resource safety

No duplicate liability.

# Errors

InvoiceConflict.

# Serialization

Issued proof and open item receipt.

# Testing

**Proposed; NotRun.** Recognize USD100 once on retry.
