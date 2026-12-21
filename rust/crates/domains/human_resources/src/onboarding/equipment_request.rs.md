# Ownership

This file owns equipment request for human_resources.

Exact planned placement: [pinned master](../../HUMAN-RESOURCES-DESIGN.md) at source line 1024; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own autonomous hiring decisions, access grants, payroll execution or posting.

# Invariants

Planned module, absent at the pin. HUMAN-RESOURCES-DESIGN.md line 1024 specifies src/onboarding/equipment_request.rs.

Required behavior: Record intended equipment only, separate from delivery or custody receipt.

Reconciliation rule: An onboarding office-equipment request retains original request ID and listed item descriptor, separately from any confirmed allocation or delivery result.

# Integration

```text
authorized candidate, employer or assignment evidence
   ↓
equipment request for human_resources
   ↓
authorized HR or independent employment consumer
```

# Scalability

No semantic limit is imposed on qualified records, native amounts or revisions. Use configurable budgets and stable cursors.

# Determinism

Freeze exact party, scope, source cut, currency and revisions. Equivalent replay cannot change monetary allocation.

# Resource safety

Use Safe Rust. Bound resource use, resume verified checkpoints and release transient state on cancellation.

# Errors

Distinguish invalid, unauthorized, partial, incomplete, conflicting and unknown outcomes. Never report unverified effects.

# Serialization

Use versioned exact native values and canonical scope, evidence and revision links. Minimize disclosed information.

# Testing

Historical case `HD84-05` (NotRun), exact verified [cross-Book acceptance catalogue](../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1844; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): Mock onboarding request R1 lists one office notebook and no independent issue receipt; display request R1 and issued quantity unknown.

HD84-05 (NotRun): Mark onboarding complete with access request and payroll registration still pending. Expected: Report distinct outstanding states; no access or payment inferred.


---



### Revision 84: equipment request for human_resources

**Planned; NotRun.** See [HUMAN-RESOURCES-DESIGN.md](../../HUMAN-RESOURCES-DESIGN.md), pinned blob `afe9af5a30a4f8db4cbcd383129e4b8860ff9401`, line 1024.

Record intended equipment only, separate from delivery or custody receipt.

Acceptance: HD84-05 (NotRun): Mark onboarding complete with access request and payroll registration still pending. Expected: Report distinct outstanding states; no access or payment inferred.
