# Specialist Common authority reconciliation

Baseline: `2d52888d0b9532e0b9586e251aad44dc9bfca575`. Evidence: opening 3,000 characters of each named design, not complete review. No upstream Rust files read. Proposed contracts are not verified APIs.

## economic_events/ECONOMIC-EVENTS-DESIGN.md

Blob: `20cd9052b778ea455d540bd00769872ce47399e0`.

Authority: Common represents and validates economic events; Accounting interprets them for recognition.

Accounting requirement: Use canonical event reference and version; preserve source provenance and accounting-specific decisions separately. Unknown event must not fabricate treatment.

Acceptance: Two unrelated consumers submit equivalent events and receive equivalent decisions under identical policies.

## currency/CURRENCY-DESIGN.md

Blob: `5182f7e3b4c568b4928582775f023bce7c8ae712`.

Authority: Universal currency infrastructure; no competing currency system.

Accounting requirement: Use canonical currency and conversion contracts; accounting selects functional currency and treatment. No USD default.

Acceptance: Missing rate blocks measurement; original currency and rate evidence retained.

## calendar/CALENDAR-DESIGN.md

Blob: `94e7f702d5e14c2a68409efc01699015f4f31e11`.

Authority: Authoritative temporal computations across calendars, time zones and financial years.

Accounting requirement: Accounting owns period governance, not date arithmetic.

Acceptance: Non-calendar fiscal year and arbitrary as-of instant; no closing prerequisite for reporting.

## standards/STANDARDS-DESIGN.md

Blob: `15f8923e25d4163a8f2c3c89e8f33e550484bbed`.

Authority: Shared standards identity, registration, versioning and historical preservation.

Accounting requirement: Accounting owns treatment and evidence-based application, not a competing standards catalogue.

Acceptance: Unknown standard yields explicit unavailable status; historic decision resolves original version.

## classification/CLASSIFICATION-DESIGN.md

Blob: `b56c73111d55faf0e16dea4d5e64b85ee1e7723e`.

Authority: Shared classification systems and mappings.

Accounting requirement: Accounting owns account purpose and recognition classification decisions, referencing shared classifications.

Acceptance: New classification version requires no consumer dispatch changes.

## financial_math/FINANCIAL-MATH-DESIGN.md

Blob: `aaf25aab10e376d01c374a42d373fae98a836e86`.

Authority: Reusable financial mathematics; valuation applies mathematics to economic measurement.

Accounting requirement: Accounting selects measurement basis and approved assumptions; delegate generic algorithms.

Acceptance: Missing canonical capability blocks final measurement; no local discount solver.

