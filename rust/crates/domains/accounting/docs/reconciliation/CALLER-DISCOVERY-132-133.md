# Pinned caller discovery — batches 132–133

Commit: 2d52888d0b9532e0b9586e251aad44dc9bfca575
Scope: rust/crates/domains; literal content search vimbai_service_accounting.
Batch 132: 80 entries, no matches, cursor 14.2.4 -> 29.2.4. Skipped: human_resources/HUMAN-RESOURCES-DESIGN.md, identity/DOMAINS-IDENTITY-DESIGN.md, insurance/INSURANCE-DESIGN.md, inventory/INVENTORY-DESIGN.md, investment/INVESTMENT-DESIGN.md, logistics/LOGISTICS-DESIGN.md, maintenance/MAINTENANCE-DESIGN.md, manufacturing/MANUFACTURING-DESIGN.md, npo/src/npo_scale.rs.
Batch 133: 80 entries, no matches, cursor 29.2.4 -> 42.2.0.10. Skipped: payables/PAYABLES-DESIGN.md, payments/PAYMENTS-DESIGN.md, payroll/PAYROLL-DESIGN.md, pensions/PENSIONS-DESIGN.md, procurement/PROCUREMENT-DESIGN.md, projects/PROJECTS-DESIGN.md, public_finance/PUBLIC-FINANCE-DESIGN.md, purchases/PURCHASES-DESIGN.md, receivables/RECEIVABLES-DESIGN.md, reporting/REPORTING-DESIGN.md, risk/RISK-DESIGN.md, sales/SALES-DESIGN.md.
All skipped reasons: search_blob_budget. Cumulative 330 examined entries, 34 skips, one own package declaration, no external literal matches yet. Traversal incomplete. Counts are entries examined, not proof of full file content coverage.

## Next verification gates
Inspect skipped files via bulk paginated reads; distinguish design references from actual imports. Inspect consumer manifests for renamed dependencies, workspace inheritance and path dependencies; search imports and reexports in application and platform scopes. Do not inspect Common or Calculations Rust implementation files. No caller allowlist in Accounting; retain compatibility until evidence-backed migration. No repository writes or tests executed. D4 remains pending.
