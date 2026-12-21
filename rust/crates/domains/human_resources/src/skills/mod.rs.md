# Ownership

This file owns the planned Human Resources skills facade boundary at `rust/crates/domains/human_resources/src/skills/mod.rs`, identified in the [pinned owner design](../../HUMAN-RESOURCES-DESIGN.md) at line 1743. It is documentation-only; no implementation or runtime availability is asserted.

# Does not own

This file does not own personnel decisions, payroll effects, identity, access grants, protected worker details, background verification procedures, scoring, monitoring or automated employment actions. Database adapters own actual transactions and storage behavior.

# Invariants

The skills boundary catalogues exactly the named child administrative record contracts, skill_assessment, skill_assignment, skill_classification_reference, skill_definition, skill_evidence, skill_gap, skill_proficiency, skill_profile, skill_validity, transferable_skill, verification. It must not initiate collection, screening, scoring, surveillance, employment decisions or external notifications. Human-reviewed owner evidence remains separate from reference presence. Missing owner evidence or permitted scope remains unqualified.

Direct required companion designs:
- [skill_assessment.rs.md](skill_assessment.rs.md)
- [skill_assignment.rs.md](skill_assignment.rs.md)
- [skill_classification_reference.rs.md](skill_classification_reference.rs.md)
- [skill_definition.rs.md](skill_definition.rs.md)
- [skill_evidence.rs.md](skill_evidence.rs.md)
- [skill_gap.rs.md](skill_gap.rs.md)
- [skill_proficiency.rs.md](skill_proficiency.rs.md)
- [skill_profile.rs.md](skill_profile.rs.md)
- [skill_validity.rs.md](skill_validity.rs.md)
- [transferable_skill.rs.md](transferable_skill.rs.md)
- [verification.rs.md](verification.rs.md)


# Integration

```text
synthetic human-reviewed owner reference or declared design catalogue
   ↓
skills local administrative record boundary
   ↓
authorized record reference consumer
```

Only existing owner-supplied, purpose-permitted administrative references are in scope; no collecting, matching, reviewing or scoring people.

# Scalability

No semantic limit is imposed on entitled skills records. Configured operational budgets and continuation boundaries may yield incomplete results; omitted records cannot be treated as absent.

# Determinism

Preserve exact scoped reference identity, owner edition, evidence status and recorded time basis. Identical synthetic authorized observations and schema editions produce identical references independent of presentation order.

# Resource safety

Use safe Rust and configured bounded resource budgets. Minimize information at the reference boundary, omitting private contents and unrelated records. Release local guards before independent owner queries; diagnostics contain no personnel data.

# Errors

Distinguish missing reference, scope unqualified, owner review pending, invalid revision and incomplete result. No unavailable record implies eligibility, disqualification, employment status or approved personnel outcome.

# Serialization

Version the record reference envelope and preserve opaque scope, source edition, time basis and explicit review status. Keep absent and unknown distinct; no applicant details, health contents or screening evidence payload is carried.

# Testing

[HR129-SKILLS-MOD] synthetic offline fixture: An inert skills catalogue of 11 exact child names is incomplete when an unrelated module replaces one named child; no record data or personnel decision is used. Confirm exact referenced edition and status, with no personnel decision or external effect. Proposed acceptance: **NotRun**. [Owner acceptance suite](../../HUMAN-RESOURCES-ACCEPTANCE-153.md).
