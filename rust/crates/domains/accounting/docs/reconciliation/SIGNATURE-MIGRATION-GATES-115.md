# Signature migration gates 115

| Functions | Proposed destination and acceptance gate |
|---|---|
| cashbook account CRUD | compatibility facade to authoritative account resolution; no independent balance mutation; retain scoped IDs |
| cashbook entry create/post/void | treatments/cash.rs and execution ports; draft has no committed effect; retry void returns original outcome; reversal links original |
| cashbook reconciliation functions | Ledger Services evidence and matching; Accounting interprets adjustments; completion binds snapshot and discrepancy disposition |
| cash flow and position queries | statements/cash_flows.rs; historical snapshot, explicit currency and completeness; no fabricated opening balance |
| created_or_null | compatibility only; distinguish absent result from failure |
| standards catalogue and requirements | policy/applicability.rs; canonical Common standards references and verified Regulatory requirements; unknown is not empty compliance |
| configuration and activation | policy/versions.rs; effective dates, atomic revision checks and trusted approval; preserve historical policy |
| account mappings | policy/framework_mapping.rs; effective scoped mappings and ambiguity rejection |
| policy creation and queries | policy/resolution.rs; deterministic precedence and immutable history |
| compliance check/history | evidence-bound accounting assessment; missing evidence indeterminate; no duplicate Compliance engine |
| reporting_currency | explicit scoped effective policy; no USD fallback; legacy String signature requires reviewed migration because it cannot represent failure |

All 41 declarations require caller and type compatibility verification. No Common or Calculations implementation inspected. No repository writes. Company accounting and departments remain pending. Existing 39 verified declarations plus 41 here = 80. No tests executed.
