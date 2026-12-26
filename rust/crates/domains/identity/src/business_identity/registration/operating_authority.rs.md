# business_identity/registration/operating_authority.rs

Design only. The Rust file does not exist and every test is **NotRun**. Kept from section 22 of the earlier design, because being registered and
being allowed to trade are different facts.

## Purpose and scope

Record the evidence that a business may carry on a named activity: a banking licence, a trading licence, a permit. Registration belongs to
`registration_evidence.rs`. Which licences the law requires belongs to Compliance.

## Interface (names provisional)

`OperatingAuthority` holds the business, the activity in the issuer's words, the place it covers, the issuing authority, the licence reference,
the dates it runs, its status as the issuer last reported it, when that was checked, and the evidence.

`status_on(date, knowledge_time) -> OperatingStatus`: `InForce`, `NotStarted`, `Expired`, `Suspended`, `Withdrawn` or `Unknown`.

## Rules

- A registered company with no licence evidence is `Unknown`, never `InForce`.
- A licence for one activity or place says nothing about another.
- A suspension or withdrawal is added as a new record. The licence as it stood before stays readable.
- Without an end date the licence is open-ended only if the issuer says so. Otherwise the end is unknown.
- The answer is evidence. It never allows or blocks a transaction by itself.

Errors: `AuthorityUnresolved`, `InvalidPeriod`, `ConflictingStatus`.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| OPA-01 | Registered company, no licence | `Unknown` |
| OPA-02 | Licence ended yesterday | `Expired`; asked for last month, `InForce` |
| OPA-03 | Lending licence, question about insurance | `Unknown` |
| OPA-04 | Issuer reports suspension today; report as known last week | `InForce` then, `Suspended` now |
| OPA-05 | Two sources, one in force and one withdrawn | `ConflictingStatus`, both kept |
