<!-- Right-of-use is not legal asset ownership; planned design only, no implementation claimed. -->

# Ownership

This file owns supported usage relationship, scope and effective terms.

# Does not own

This file does not own transferring title, originating debt or posting.

# Invariants

Match exact lease and component/Book/term IDs to separate physical asset identity. Equal display serial no merge. Authorized changed term creates successor use edition without historical or ownership rewrite.

# Integration

~~~text
Approved lease-use evidence
   ↓
Right-of-use is not legal asset ownership
   ↓
Assets use view and Accounting intake
~~~

# Scalability

Page effective scoped components and links.

# Determinism

Pin legal use term and stable asset references.

# Resource safety

No implied grant or transfer from read view.

# Errors

LeaseScopeMismatch, UseEvidenceMissing, IdentityAmbiguous.

# Serialization

Lease/component/use IDs and effective evidence.

# Testing

**Proposed; NotRun.** Same printed serial on owned and leased records stays distinct; no acquisition inferred.
