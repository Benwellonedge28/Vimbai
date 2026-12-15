# Public API family migration gates — 111

Evidence: existing PUBLIC-API-PRESERVATION.md and source reconciliation records in this archive, pinned baseline 2d52888d0b9532e0b9586e251aad44dc9bfca575. This is family-level allocation, not a verified symbol or caller inventory.

| Existing family | Proposed target under src/ | Required preservation or correction |
|---|---|---|
| `balance_sheet` | `statements/financial_position` | Preserve signed balances and explicit as-of scope; reject incomplete snapshot certification |
| `cash_flow_schedule` | `statements/cash_flows` | Separate projections from actuals; include initial investment in applicable projection totals |
| `cashbook` | `treatments/cash` | Require durable receipt for posted status; pending and repeated void must not change committed balance |
| `company_accounting` | `treatments/equity` | Preserve capital and distribution treatment; operational company registration stays with its authority |
| `departments` | `perspectives/responsibility` | Preserve dimensional attribution; prevent duplicate allocation and cross-period contamination |
| `fund_accounting` | `perspectives/fund` | Preserve restricted fund treatment and reconcile movements to authoritative ledger evidence |
| `ifrs_reports` | `statements/definitions; statements/notes` | Preserve statement and note semantics; bind approval to exact revision |
| `intercompany` | `perspectives/consolidation` | Require reciprocal evidence, currency and perimeter; matching evidence from Ledger Services |
| `ledger_book` | `execution/ports; execution/outcome_resolution` | Preserve queries and proof access through Ledger Services; route mutations through validated execution; no committed deletion |
| `revenue_recognition` | `treatments/revenue` | Preserve allocation and partial recognition; delegate reusable arithmetic; stable occurrence identity |
| `standards` | `policy/applicability; policy/framework_mapping` | Preserve framework selection and mappings; missing compliance evidence is not pass |

All legacy entry points remain until each symbol has a signature, caller inventory, target, compatibility disposition, historical fixture and passing build. No hardcoded consumer dispatch. Missing upstream interface blocks migration; do not implement substitute Common or Calculations methods.
