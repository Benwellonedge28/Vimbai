# Verified direct dependencies and candidate boundaries

Pinned commit: `2d52888d0b9532e0b9586e251aad44dc9bfca575`.

Cargo.toml directly depends on vimbai_common, vimbai_store (adapters/database), vimbai_ledger_core (kernel/ledger-core), vimbai_ledger_services (kernel/ledger-services), serde and serde_json. No direct calculations dependency is declared. This does not prove calculations are duplicated or absent transitively.

Common tree: 50 entries; visible directories actuarial, calendar, classification, commodities, contracts, currency, economic_events, financial_instruments, financial_math, internationalisation, jurisdiction, market_data, standards, statistics, units, valuation, src, tests. Inspect actual exports before selecting contracts.

Calculations tree: 458 entries; first page shows advisory, assurance, budgeting, capital_valuation, cost_accounting, equity_payroll. Remaining pages and implementation bodies pending.

## Review gates
- Direct store access: inspect whether each use persists accounting-owned state or bypasses ledger authority. Preserve legitimate accounting state; do not create competing ledger storage.
- Direct core and services dependencies: inspect each call and retain canonical integrity contracts; do not assume all core imports are inappropriate.
- Calculation reuse: compare existing formulas and shared exports, including rounding, error and precision semantics. Replace only with proven equivalent or intentionally corrected authoritative algorithms.
- Common and regulatory standards: distinguish source definitions from accounting policy application. No duplicate catalogues without justified ownership.
- Consumer independence: inspect callers and dependency direction before changing public exports. Keep compatibility until migration tests pass.
