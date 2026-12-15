# Batch 074 — compliance, currency and chart authority

Pinned commit: 2d52888d0b9532e0b9586e251aad44dc9bfca575.

## Source evidence
- departments.rs, blob 2a63eb1888a7938d9a2ace7de585a711fdcc91dc, characters 44001–48192, EOF. Tests assert zero ratios and Good efficiency for no revenue and 50 expenses; assert DETACH DELETE for allocation replacement. Preserve cost distribution and comparison interfaces, not these defective semantics. Historical active membership must be resolved as of the reporting interval.
- standards.rs, blob e9d3c383d375815a9db61c4bd7807cfec0b557d6, characters 18001–24500, next 24501. run_compliance_check initializes pass even without evidence, accepts caller statuses, deletes all organisation checks before creating replacements. reporting_currency selects first nonempty value and defaults USD on missing data or store error. policy_for_area selects first match from 1000 rows. Unknown standards return empty requirements in existing tests.
- chart.rs, blob 89dd720a678bd1a762a932e4afd01690a7390c31, characters 5001–11500, next 11501. Role-based chart includes accrued expenses, contra-revenue, exchange gains/losses, share capital/premium, retained earnings, doubtful allowance, payroll liabilities and other useful roles. Fixed tier templates and default asset suspense classification are not universal accounting rules.

## Target contract
Assessment identity binds organisation, book, framework revision, requirement set, policy revision, effective interval, recording watermark and evidence references. Missing, conflicting or stale evidence is indeterminate; explicit applicability evidence required for not applicable. Unknown status or requirement fails validation. Preserve prior assessments and atomically publish a complete new assessment or expose incomplete status. No compliance certification from caller assertions alone. Regulatory owns requirements; Common owns standard references; Accounting owns accounting-specific evaluation; Compliance owns broader compliance coordination. No new generic compliance engine.

Currency resolution must bind entity, book, framework, effective interval and purpose (functional, transaction, presentation). Missing configuration, ambiguous configuration and dependency failure are distinct outcomes. No USD fallback. Consume Common currency contracts; no duplicate conversion. Policy selection requires complete scoped revision resolution, not first match or truncated list.

Chart templates are versioned optional configurations; roles are extensible and resolved through existing ledger services with Accounting classification policy. Preserve historical account identities and role mappings. Unknown roles require review, never silent substitution. Suspense may have debit or credit position; determine presentation from evidence and applicable policy. No universal legal assumptions about share premium. Payroll liabilities may require separate beneficiary dimensions. Department metrics use Common numerical contracts and explicit undefined ratios; allocation history immutable, supersession does not erase committed effects. No Common or Calculations Rust files inspected.

## Acceptance
See paired fixtures. All are specifications, not executed tests. No repository writes. Adapter atomicity and full caller migration remain unverified.
