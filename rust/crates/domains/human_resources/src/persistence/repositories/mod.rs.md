# Ownership

This file owns the planned Human Resources repositories facade boundary at `rust/crates/domains/human_resources/src/persistence/repositories/mod.rs`, identified in the [pinned owner design](../../../HUMAN-RESOURCES-DESIGN.md) at line 3000. It is documentation-only; no implementation or runtime availability is asserted.

# Does not own

This file does not own personnel decisions, payroll effects, identity, access grants, protected worker details, background verification procedures, scoring, monitoring or automated employment actions. Database adapters own actual transactions and storage behavior.

# Invariants

The repositories boundary catalogues exactly the named child administrative record contracts, appointments, assignments, attendance, benefit_enrolments, candidates, compensation_terms, employment, employment_cases, employment_revisions, leave_entitlements, leave_movements, performance, personnel, positions, qualifications, recruitment, separation, timesheets, workforce. It must not initiate collection, screening, scoring, surveillance, employment decisions or external notifications. Human-reviewed owner evidence remains separate from reference presence. Missing owner evidence or permitted scope remains unqualified.

Direct required companion designs:
- [appointments.rs.md](appointments.rs.md)
- [assignments.rs.md](assignments.rs.md)
- [attendance.rs.md](attendance.rs.md)
- [benefit_enrolments.rs.md](benefit_enrolments.rs.md)
- [candidates.rs.md](candidates.rs.md)
- [compensation_terms.rs.md](compensation_terms.rs.md)
- [employment.rs.md](employment.rs.md)
- [employment_cases.rs.md](employment_cases.rs.md)
- [employment_revisions.rs.md](employment_revisions.rs.md)
- [leave_entitlements.rs.md](leave_entitlements.rs.md)
- [leave_movements.rs.md](leave_movements.rs.md)
- [performance.rs.md](performance.rs.md)
- [personnel.rs.md](personnel.rs.md)
- [positions.rs.md](positions.rs.md)
- [qualifications.rs.md](qualifications.rs.md)
- [recruitment.rs.md](recruitment.rs.md)
- [separation.rs.md](separation.rs.md)
- [timesheets.rs.md](timesheets.rs.md)
- [workforce.rs.md](workforce.rs.md)


# Integration

```text
synthetic human-reviewed owner reference or declared design catalogue
   ↓
repositories local administrative record boundary
   ↓
authorized record reference consumer
```

Only existing owner-supplied, purpose-permitted administrative references are in scope; no collecting, matching, reviewing or scoring people.

# Scalability

No semantic limit is imposed on entitled repositories records. Configured operational budgets and continuation boundaries may yield incomplete results; omitted records cannot be treated as absent.

# Determinism

Preserve exact scoped reference identity, owner edition, evidence status and recorded time basis. Identical synthetic authorized observations and schema editions produce identical references independent of presentation order.

# Resource safety

Use safe Rust and configured bounded resource budgets. Minimize information at the reference boundary, omitting private contents and unrelated records. Release local guards before independent owner queries; diagnostics contain no personnel data.

# Errors

Distinguish missing reference, scope unqualified, owner review pending, invalid revision and incomplete result. No unavailable record implies eligibility, disqualification, employment status or approved personnel outcome.

# Serialization

Version the record reference envelope and preserve opaque scope, source edition, time basis and explicit review status. Keep absent and unknown distinct; no applicant details, health contents or screening evidence payload is carried.

# Testing

[HR129-PERSISTENCE-REPOSITORIES-MOD] synthetic offline fixture: An inert repositories catalogue of 19 exact child names is incomplete when an unrelated module replaces one named child; no record data or personnel decision is used. Confirm exact referenced edition and status, with no personnel decision or external effect. Proposed acceptance: **NotRun**. [Owner acceptance suite](../../../HUMAN-RESOURCES-ACCEPTANCE-153.md).
