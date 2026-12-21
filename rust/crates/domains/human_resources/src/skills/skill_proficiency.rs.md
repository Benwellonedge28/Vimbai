# Ownership

This file owns the planned Human Resources skill proficiency administrative record reference contract at `rust/crates/domains/human_resources/src/skills/skill_proficiency.rs`, identified in the [pinned owner design](../../HUMAN-RESOURCES-DESIGN.md) at line 1748. It is documentation-only; no implementation or runtime availability is asserted.

# Does not own

This file does not own personnel decisions, payroll effects, identity, access grants, protected worker details, background verification procedures, scoring, monitoring or automated employment actions. Database adapters own actual transactions and storage behavior.

# Invariants

Only supplied skill evidence reference and its review status are exposed; no proficiency score is calculated or used for personnel decisions. Missing owner evidence or permitted scope remains unqualified.

# Integration

```text
synthetic human-reviewed owner reference or declared design catalogue
   ↓
skill proficiency local administrative record boundary
   ↓
authorized record reference consumer
```

Only existing owner-supplied, purpose-permitted administrative references are in scope; no collecting, matching, reviewing or scoring people.

# Scalability

No semantic limit is imposed on entitled skill proficiency records. Configured operational budgets and continuation boundaries may yield incomplete results; omitted records cannot be treated as absent.

# Determinism

Preserve exact scoped reference identity, owner edition, evidence status and recorded time basis. Identical synthetic authorized observations and schema editions produce identical references independent of presentation order.

# Resource safety

Use safe Rust and configured bounded resource budgets. Minimize information at the reference boundary, omitting private contents and unrelated records. Release local guards before independent owner queries; diagnostics contain no personnel data.

# Errors

Distinguish missing reference, scope unqualified, owner review pending, invalid revision and incomplete result. No unavailable record implies eligibility, disqualification, employment status or approved personnel outcome.

# Serialization

Version the record reference envelope and preserve opaque scope, source edition, time basis and explicit review status. Keep absent and unknown distinct; no applicant details, health contents or screening evidence payload is carried.

# Testing

[HR129-SKILLS-SKILL-PROFICIENCY] synthetic offline fixture: Synthetic self-reported and owner-reviewed references preserve their distinct evidence status. Confirm exact referenced edition and status, with no personnel decision or external effect. Proposed acceptance: **NotRun**. [Owner acceptance suite](../../HUMAN-RESOURCES-ACCEPTANCE-153.md).
