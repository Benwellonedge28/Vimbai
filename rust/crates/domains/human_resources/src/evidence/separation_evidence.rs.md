<!-- Actual exit and separate downstream receipts; planned design only, no implementation claimed. -->

# Ownership

This file owns retain original confirmed case evidence and outstanding stage proof refs.

# Does not own

This file does not own revoking access or running pay.

# Invariants

Future notice doesn't create actual exit; actual exit doesn't itself prove access changed or settlement.

# Integration

~~~text
Private notice, operative exit and scope-matching owner proofs
   ↓
Actual exit and separate downstream receipts
   ↓
Offboarding evidence
~~~

# Scalability

Resolve precise valid period and original worker scope.

# Determinism

Pin source date role and document versions.

# Resource safety

Do not disclose sensitive reason in generic status views.

# Errors

ExitUnverified, OwnerStageUnknown.

# Serialization

Retain stages/proofs as independent references.

# Testing

**Proposed; NotRun.** Confirm exit absent access/settlement receipts and report each unknown.
