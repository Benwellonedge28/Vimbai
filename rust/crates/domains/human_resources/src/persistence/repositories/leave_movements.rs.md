# Ownership

This file owns the planned Human Resources leave movements administrative record reference contract at `rust/crates/domains/human_resources/src/persistence/repositories/leave_movements.rs`, identified in the [pinned owner design](../../../HUMAN-RESOURCES-DESIGN.md) at line 3013. It is documentation-only; no implementation or runtime availability is asserted.

# Does not own

This file does not own personnel decisions, payroll effects, identity, access grants, protected worker details, background verification procedures, scoring, monitoring or automated employment actions. Database adapters own actual transactions and storage behavior.

# Invariants

Leave movement reference and entitlement edition must remain linked; proposal does not become approved usage. Missing owner evidence or permitted scope remains unqualified.

# Integration

```text
synthetic human-reviewed owner reference or declared design catalogue
   ↓
leave movements local administrative record boundary
   ↓
authorized record reference consumer
```

Only existing owner-supplied, purpose-permitted administrative references are in scope; no collecting, matching, reviewing or scoring people.

# Scalability

No semantic limit is imposed on entitled leave movements records. Configured operational budgets and continuation boundaries may yield incomplete results; omitted records cannot be treated as absent.

# Determinism

Preserve exact scoped reference identity, owner edition, evidence status and recorded time basis. Identical synthetic authorized observations and schema editions produce identical references independent of presentation order.

# Resource safety

Use safe Rust and configured bounded resource budgets. Minimize information at the reference boundary, omitting private contents and unrelated records. Release local guards before independent owner queries; diagnostics contain no personnel data.

# Errors

Distinguish missing reference, scope unqualified, owner review pending, invalid revision and incomplete result. No unavailable record implies eligibility, disqualification, employment status or approved personnel outcome.

# Serialization

Version the record reference envelope and preserve opaque scope, source edition, time basis and explicit review status. Keep absent and unknown distinct; no applicant details, health contents or screening evidence payload is carried.

# Testing

[HR129-PERSISTENCE-REPOSITORIES-LEAVE-MOVEMENTS] synthetic offline fixture: A synthetic 1-day request and 1-day recorded movement have separate status. Confirm exact referenced edition and status, with no personnel decision or external effect. Proposed acceptance: **NotRun**. [Owner acceptance suite](../../../HUMAN-RESOURCES-ACCEPTANCE-153.md).
