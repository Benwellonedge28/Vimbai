<!-- Creditor-scoped duplicate invoice detection; planned design only, no implementation claimed. -->

# Ownership

This file owns import duplicate disposition under scoped source identity.

# Does not own

This file does not own creditor registration, issuing or recognizing bills.

# Invariants

Exact reimport resolves original scoped creditor intake. Same vendor number under another issuer is separate. Under same identity with conflicting content, hold both references for review without creating a new liability.

# Integration

~~~text
Qualified creditor and document evidence
   ↓
Creditor-scoped duplicate invoice detection
   ↓
Intake and open-item owner
~~~

# Scalability

Index by scoped issuer/document rather than global number.

# Determinism

Pin issuer namespace and revision.

# Resource safety

No payable effect from staged import.

# Errors

DuplicateIntake, CreditorMismatch, DocumentConflict.

# Serialization

Creditor/doc source and original intake ID, raw supplier number.

# Testing

**Proposed; NotRun.** Repeat USD100 same creditor bill stays one; another creditor's equal number is distinct.
