# Partnerships domain boundary — Revision 61

Source: rust/crates/domains/partnerships/PARTNERSHIPS-DESIGN.md at ba0466dca2a0e33d60f482d6bab25210bc2128e7. Full retrieval: 83,491 characters; selected ownership passages reviewed, not a source-code audit.

Evidence: design identifies retirement payable based on supplied capital/current account/goodwill, unconditional exclusion of goodwill from death settlement, and one implemented goodwill journal treatment. Historical calculations require the applicable agreement version. Contractual goodwill compensation is distinct from recognised goodwill. Deterministic residual allocation is required.

| Capability | Disposition | Acceptance criterion |
|---|---|---|
| Profit appropriation | Delegate generic allocation to Common; Partnerships supplies agreement rules | 100.00 split equally returns 33.34,33.33,33.33 with explicit stable tie order; total 100.00 |
| Capital/current account settlement | Retain unique pure composition candidate in equity_payroll; balances supplied by authoritative caller | 1000 capital + 200 current + 50 approved compensation - 30 advances = 1220; no balance retrieval |
| Admission and retirement | Preserve existing partnership_changes until equivalence; Ownership supplies fractions | Old and new interests each sum to one; no inferred legal entitlement |
| Death settlement | Same numerical composition with explicit agreement-derived components | Zero goodwill only when supplied; missing entitlement is error, not zero |
| Goodwill | Delegate valuation; pure proportional compensation candidate | 12000 agreed value times 1/4 = 3000; no asset recognition or journal |
| Dissolution | Preserve partnership_closure pure settlement candidate | 1000 proceeds less 400 supplied obligations leaves 600 before partner allocation; negative residual explicit, no invented priority |
| Interest and revaluation | Delegate Financial Math and Valuation | Explicit dates, rates and model; no fixed monthly convention |
| Tax and consolidation | Taxation and Accounting own determinations; delegate numerical foundations | No automatic capital gain classification or consolidation from ownership fraction |

Dependencies: Common Money, Financial Mathematics, Calendar, Valuation and exact fractions. No domain dependency, persistence, posting, policy lookup, agreement interpretation or authorisation inside pure functions. Versioned numerical inputs must reproduce historical results; missing inputs fail explicitly. Preserve existing APIs until canonical availability, consumer migration, precision and regression equivalence are proven. OVL-060, OVL-059, OVL-116, OVL-148, OVL-210 remain open. No new partnership package justified. No Common, domain or ledger changes.
