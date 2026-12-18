# Revision 138 — Canonical interface inventory gate

Common pinned design baseline ba0466dca2a0e33d60f482d6bab25210bc2128e7; repository context inventory complete, 50 entries, three pages. Calculations source baseline differs (77fab4aae4704665ce848f2b9cacdaf500b8b285); re-pin both before implementation.

Financial Math, Valuation, Statistics, Actuarial, Calendar, Market Data and Units directories contain design documents only at this Common baseline. Existing root source includes money.rs, fx.rs, dates.rs, normal.rs, numbers.rs, currencies.rs and lib.rs. File existence is not proof of callable interfaces or numerical equivalence. No individual Common Rust files were read in this revision, consistent with design-only reconciliation.

| Capability | Inventory evidence | Migration gate |
|---|---|---|
| NPV/IRR/discounting/ratios | Financial Math design only | Blocked pending implemented API |
| Derivative pricing/NRV | Valuation design only | Blocked |
| Forecasting/quantiles | Statistics design only; root normal.rs exists | Blocked; verify specific functions |
| Pension models | Actuarial design only | Blocked |
| Money/FX/dates | root source files exist | Candidate; signatures and equivalence unverified |
| Market observations/units | design only | Blocked |

Retain all existing implementations and interfaces until replacement is verified. No Common changes, no local duplicate fallback, no retirement. Verify current same-commit inventory, public exports, feature flags, error/precision contracts, independent fixtures and consumer graph before migration. All 300 findings remain open. No tests run.


## TRUST design upgrade: implementation handoff

Vimbai Common owns exact value and unit semantics. Calculations remains consumer-independent and pure; no calculation result establishes ledger posting, payment or policy approval.

See [repository adoption and verification](../../../../review/BATCH-118-REPOSITORY-ADOPTION.md). The existing design above is retained verbatim. These additions are proposed requirements, not runtime evidence or blanket supersession.
