<!-- Legacy debtor relationship mapping; planned design only, no implementation claimed. -->

# Ownership

This file owns exact source-to-target debtor bindings prior to qualification.

# Does not own

This file does not own migration activation or OCR approval.

# Invariants

Matching totals cannot repair a wrong debtor link or qualify an uncertain extraction.

# Integration

~~~text
Source IDs and import crosswalk
   ↓
Legacy debtor relationship mapping
   ↓
Open-item intake validation
~~~

# Scalability

Stream scoped mappings.

# Determinism

Pin crosswalk, cutoff and source IDs.

# Resource safety

Retain originals and minimize private diagnostics.

# Errors

AmbiguousMapping and WrongDebtor differ.

# Serialization

Store stable scoped IDs with mapping edition and disposition.

# Testing

**Proposed; NotRun.** Swap debtor links with equal totals; migration remains blocked.
