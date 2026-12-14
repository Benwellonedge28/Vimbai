# Revision 140 — Workspace and consumer discovery

Pinned source commit: `77fab4aae4704665ce848f2b9cacdaf500b8b285`. Persistent rust context `f018f0a5-8b22-4d8b-b913-b227dc797cb0`.

## Evidence
- `rust/Cargo.toml` blob `b509c6f4df352a5d178b678eb7affce1419792e9`, EOF: all sixteen calculations packages are workspace members. Membership is not a runtime dependency.
- `rust/CALCULATOR-PORT.md` blob `eb64e4c306b951e2e9d50b3bfb31da532fe904c1`, partial read, next offset 8001: tracker reports 169 stateless calculators, 45 through Rust library, 17 served at /calc/. Historical claims, not current verified runtime counts.
- Persistent inventory scan: 3 pages, 150 entries, incomplete. Resume same context. Cargo.lock remains uninspected.

## Consumer register
| Package | Workspace member | External consumers | Retirement |
|---|---|---|---|
| advisory | Confirmed | Unverified | Blocked |
| assurance | Confirmed | Unverified | Blocked |
| budgeting | Confirmed | Unverified | Blocked |
| capital_valuation | Confirmed | Unverified | Blocked |
| cost_accounting | Confirmed | Unverified | Blocked |
| equity_payroll | Confirmed | Unverified | Blocked |
| group_accounting | Confirmed | Unverified | Blocked |
| ifrs | Confirmed | Unverified | Blocked |
| market_risk | Confirmed | Unverified | Blocked |
| performance_measures | Confirmed | Unverified | Blocked |
| ratios_statements | Confirmed | Unverified | Blocked |
| reporting | Confirmed | Unverified | Blocked |
| tax | Confirmed | Unverified | Blocked |
| tax_reporting | Confirmed | Unverified | Blocked |
| treasury_fx | Confirmed | Unverified | Blocked |
| variance | Confirmed | Unverified | Blocked |

Confirmed internal edges from prior manifest review: cost_accounting -> capital_valuation; tax_reporting -> reporting; all sixteen -> common. Preserve these until replacement verification.

## Next steps
Resume inventory; enumerate Cargo manifests, inspect dependency aliases and feature flags; finish calculator tracker and inspect lockfile; trace dispatch, bindings and tests. Distinguish workspace membership, declared dependencies and actual invocation. Record each consumer with pinned blob evidence and compatibility requirements. No retirement until complete discovery, equivalent canonical APIs, migration tests and approval. No Common or domain changes. No Rust tests run. All 300 findings remain open.
