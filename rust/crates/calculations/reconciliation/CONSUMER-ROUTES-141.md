# Revision 141 — Consumer inventory and route contracts

Pinned source commit: `77fab4aae4704665ce848f2b9cacdaf500b8b285`. Persistent context `f018f0a5-8b22-4d8b-b913-b227dc797cb0` now contains six pages and 262 entries; inventory incomplete. A larger scan request was rejected as outside the allowed range; retry with eight pages and twenty seconds advanced three pages.

`rust/CALCULATOR-PORT.md` (blob `eb64e4c306b951e2e9d50b3bfb31da532fe904c1`) retrieved to EOF across revisions 140–141. Selected tracker mappings, not verified dispatch code:

| Route | Documented implementation |
|---|---|
| /npv | finance::discounting::quick_npv |
| merger-valuation-value | capital_valuation::merger |
| deal-structuring-structure | capital_valuation::corporate_events |
| kpi-tracking-track | reporting::analysis |
| ifrs-9-classify | ifrs::instruments |
| ifrs-2-calculate | ifrs::share_based |
| ifrs-15-recognize | ifrs::revenue |
| tax-calculate | tax::corporate |

Preserve percentage versus decimal rate semantics, route names, JSON contracts, errors, parity tests, gateway addresses and offline callers. Tracker references `tests/test_unrouted_maths.py`, `rust/apps/api-server/tests/parity` and `scripts/gateway_addresses.py`; actual files and execution remain unverified. Historical tracker references are not proof of current dispatch or runtime behaviour. NPV fixture: outlay 100, receipt 110, percentage input 10, decimal rate 0.10, NPV zero before rounding. Do not silently reinterpret rates.

## Manifest candidates discovered

- rust/apps/api-server/Cargo.toml
- rust/apps/local-runtime/Cargo.toml
- rust/apps/store-move/Cargo.toml
- rust/apps/sync-server/Cargo.toml
- rust/apps/worker/Cargo.toml
- rust/crates/adapters/database/Cargo.toml
- rust/crates/adapters/gateway/Cargo.toml

These are candidates only; inspect dependency declarations, aliases, features and actual call sites before assigning consumer edges. Continue inventory from saved context, then inspect dispatch and lockfile. No retirement authorised, no code changes, no tests executed, 0/300 findings closed. All existing interfaces remain protected.
