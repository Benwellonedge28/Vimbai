<!-- Interrupted restore without writer activation; planned design only, no implementation claimed. -->

# Ownership

This file owns recovering staged local restore progress without granting write authority.

# Does not own

This file does not own assigning a writer or issuing ledger receipts.

# Invariants

Restore resumes side-effect-free; original operation lookup resolves prior durable outcomes and a fresh writer decision is required.

# Integration

~~~text
Restore journal and owner receipts
   ↓
Interrupted restore without writer activation
   ↓
Recovery controller
~~~

# Scalability

Resume through bounded verified checkpoints.

# Determinism

Pin snapshot edition and original operation identity.

# Resource safety

Keep staged copy non-authoritative while writer proof is absent.

# Errors

RestoreIncomplete and WriterActivationRequired differ.

# Serialization

Persist staged snapshot, checkpoint and scoped owner receipts.

# Testing

**Proposed; NotRun.** Kill after durable commit but before UI reply; restored device resolves original receipt and cannot become writer on its own.
