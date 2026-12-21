<!-- Link return evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns Associate authorization, receipt and credit as independent return references.

# Does not own

This file does not own Refund initiation or monetary posting.

# Invariants

Return approval alone cannot decrease purchase balance

# Integration

~~~text
Return and supplier credit owners
   ↓
Link return evidence
   ↓
Purchase read model
~~~

# Scalability

Page linked independent facts

# Determinism

Preserve operation IDs and provenance per stage

# Resource safety

No second consumption on replay

# Errors

Evidence mismatch leaves stage unqualified

# Serialization

Return ID, stage, scope and source receipt

# Testing

**Proposed; NotRun.** Two authorized one received and credited no refund
