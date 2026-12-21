# Ownership

This file owns definition version for Workflow.

Exact planned location: [pinned master](../../../WORKFLOW-DESIGN.md) line 488; design only, not implementation or execution evidence.

# Does not own

This file does not own native scheduling infrastructure, credential issuance, financial posting or an external owner effect.

# Invariants

Planned module; absent at the pin. WORKFLOW-DESIGN.md line 488 specifies src/definitions/versioning/definition_version.rs.

Required behavior: Bind immutable definition revision to newly created instance. Later activation does not rewrite a running instance graph.

Reconciliation rule: Definition version records immutable exact reference for a historical instance and separates it from current definition revision.

# Integration

```text
authorised process definition and qualified participant or owner evidence
   ↓
definition version for Workflow
   ↓
authorised process coordinator or independent domain owner
```

# Scalability

No semantic limit is imposed on qualified workflow instances, occurrences or retained receipts. Page by stable scope and enforce explicit memory and work budgets.

# Determinism

Freeze scope, workflow cut, versions, owner evidence and stable ordering. Use exact amounts and versioned rounding or conversion policy.

# Resource safety

Safe Rust only. Use checked resources and bounded pages. Cancellation must preserve prior authoritative effects and their receipts.

# Errors

Distinguish validation, unauthorized scope, conflict, insufficient capacity, unsupported and unknown outcome. Do not expose protected details or infer success from missing evidence.

# Serialization

Version persisted or exchanged evidence. Bind scope, definition and step identity, receipt type, revision and original operation reference. Do not serialize credentials; transient state has no independent wire format.

# Testing

Historical named case `WA72-09` (NotRun), verified [catalogue](../../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1584.

File-specific proposed acceptance (NotRun): Instance I1 references revision 4 while definition now revision 5; historical projection retains revision 4.

WA72-09 (NotRun): Workflow revision changes while an old instance is waiting on a child run. Expected: Old instance pins old definition and safely resumes; incompatible migration requires explicit owner decision and history proof.


---



### Revision 72: Definition Version For Workflow

**Planned; NotRun.** `src/definitions/versioning/definition_version.rs` is absent from `2187ba166dcc`; see [WORKFLOW-DESIGN.md](../../../WORKFLOW-DESIGN.md), pinned blob `e7c14bee03a3e730b84b5ff8c4a6ad4d7d3ad7d3`, line 488.

Bind immutable definition revision to newly created instance. Later activation does not rewrite a running instance graph.

Acceptance: WA72-09 (NotRun): Workflow revision changes while an old instance is waiting on a child run. Expected: Old instance pins old definition and safely resumes; incompatible migration requires explicit owner decision and history proof.
