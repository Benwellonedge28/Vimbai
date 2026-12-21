# Ownership

This file owns invitation registry for Tenancy.

Exact planned location: [pinned master](../../TENANCY-DESIGN.md) line 650; design only, not implementation or execution evidence.

# Does not own

This file does not own authentication, role definition, Book classification, encryption or financial posting.

# Invariants

Revision 75 source evidence: Planned module; absent at the pin. TENANCY-DESIGN.md line 650 specifies src/invitations/invitation_registry.rs.

Required behavior: Persist original issue operation and hashed/durable references separately from per-channel notification copies. Do not duplicate on retried sends.

Planned module; absent at the pin. TENANCY-DESIGN.md line 650 specifies src/invitations/invitation_registry.rs.

Required behavior: Provide stable logical request and replay result; atomic consumption where supported.

Reconciliation rule: Invitation registry preserves exact invitation IDs and prior observed outcome even when a later request is incomplete.

# Integration

```text
qualified identity or ownership relationship evidence
   ↓
invitation registry for Tenancy
   ↓
authorised Book service, Access Control or Security policy consumer
```

# Scalability

No semantic limit is imposed on qualified Books, memberships or retained history. Page by stable scope and enforce explicit memory and work budgets.

# Determinism

Freeze scope, generation cut, versions, owner evidence and stable ordering. Use exact amounts and versioned rounding or conversion policy.

# Resource safety

Safe Rust only. Use checked resources and bounded pages. Cancellation must preserve prior authoritative effects and their receipts.

# Errors

Distinguish validation, unauthorized scope, conflict, insufficient capacity, unsupported and unknown outcome. Do not expose protected details or infer success from missing evidence.

# Serialization

Version persisted or exchanged evidence. Bind scope, Book/organisation identity, evidence type, revision and original operation reference. Do not serialize credentials; transient state has no independent wire format.

# Testing

Historical named case `BK73-08` (NotRun), verified [catalogue](../../../books/PROFILE-ACCEPTANCE.md) line 1605.

File-specific proposed acceptance (NotRun): Synthetic I1 observed expired and I2 missing outcome remain distinct records; I2 is unknown, not expired or accepted.

BK73-08 (NotRun): Server commits Book and owner link but create response is lost before local cache commit. Expected: Use original operation and durable receipt; exact readback yields one Book and valid owner. No early ready status or duplicate.

IN75-04 (NotRun): One multi-recipient request is retried after some inbox writes are committed. Expected: Resume durable recipient checkpoints. Intended result per recipient occurs once, and other recipients' details stay hidden.


---



### Revision 73: Invitation Registry For Tenancy

**Planned; NotRun.** `src/invitations/invitation_registry.rs` is absent from `2187ba166dcc`; see [TENANCY-DESIGN.md](../../TENANCY-DESIGN.md), pinned blob `80ecef0492b61ce14f3fa9668461d98a8460a7a3`, line 650.

Provide stable logical request and replay result; atomic consumption where supported.

Acceptance: BK73-08 (NotRun): Server commits Book and owner link but create response is lost before local cache commit. Expected: Use original operation and durable receipt; exact readback yields one Book and valid owner. No early ready status or duplicate.


### Revision 75: Invitation Registry For Tenancy

**Planned; NotRun.** `src/invitations/invitation_registry.rs` is absent from `2187ba166dcc`; see [TENANCY-DESIGN.md](../../TENANCY-DESIGN.md), pinned blob `80ecef0492b61ce14f3fa9668461d98a8460a7a3`, line 650.

Persist original issue operation and hashed/durable references separately from per-channel notification copies. Do not duplicate on retried sends.

Acceptance: IN75-04 (NotRun): One multi-recipient request is retried after some inbox writes are committed. Expected: Resume durable recipient checkpoints. Intended result per recipient occurs once, and other recipients' details stay hidden.
