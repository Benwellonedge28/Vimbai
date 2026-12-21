<!-- Wire acknowledgement maps only transport evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns binding acknowledgement to exact attempt and optional owner outcome.

# Does not own

This file does not own delivery retries, applying changes or verifying posting independently.

# Invariants

Distinguish logical delivery ID and attempt. Protocol acknowledgement can prove reception only as defined for exact response; independent consumer result needed for application. Always match same scope, retain unresolved class when absent.

# Integration

~~~text
Transport result and optional owner receipt
   ↓
Wire acknowledgement maps only transport evidence
   ↓
Webhooks and consumer reconciliation
~~~

# Scalability

Page many attempts without collapsing unresolved.

# Determinism

Pin response, attempt and mapping version.

# Resource safety

Limit diagnostics and decline cross-owner linkage.

# Errors

AcknowledgementUnknown, AttemptMismatch, ApplicationUnverified.

# Serialization

Logical and attempt IDs, status and distinct outcome reference.

# Testing

**Proposed; NotRun.** Received response without owner result stays transport-acknowledged, not applied or posted.
