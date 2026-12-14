# Source reconciliation — initial pinned inventory (Revision 108)

Repository: Benwellonedge28/Vimbai. Source commit: `77fab4aae4704665ce848f2b9cacdaf500b8b285`. Context: `26e0d0ee-68b1-4ba3-b5a1-3e4b5e685e7f`. Original design baseline remains unchanged. Scan: 3 pages, 132 entries (files and directories), incomplete. First page inspected; four manifests read completely.

| Package | Manifest blob | Observed dependencies | Version metadata |
|---|---|---|---|
| advisory | a81b4dfd477d794d1c04b9bd1313d8a68815dbae | vimbai_common, serde, serde_json | workspace |
| assurance | b63915989bc775b3e4aad88dea32e141a5675ac1 | vimbai_common, serde, serde_json | 0.1.0, edition 2021 |
| budgeting | 19dfe4e6197178d057866d7b08c37acc5d9ed606 | vimbai_common, serde, serde_json | workspace |
| capital_valuation | 2e4f6634f33cd740f14833cea74bf337d402c723 | vimbai_common, serde, serde_json | workspace |

All four use ../../common and workspace serde dependencies. No direct domain or ledger dependency declared in these manifests; transitive dependencies remain unverified. Assurance metadata differs; do not change until workspace policy is verified. Serde dependencies alone do not establish impurity; inspect actual use before proposing removal.

Observed source paths (inventory only, contents not read):
- advisory/src/: audit.rs, contracts.rs, lib.rs, portfolios.rs, studies.rs, substantive_testing.rs, treasury.rs.
- assurance/src/: due_diligence.rs, evidence.rs, going_concern.rs, governance.rs, lib.rs.
- budgeting/src/: budget.rs, capex.rs, cash.rs, flexible.rs, forecasting.rs, lib.rs, master.rs, zero_based.rs.
- capital_valuation/src/ directory observed; children pending page inspection.

Next: finish pinned scan, inspect remaining pages and manifests, read source in full, record public symbols and consumers, compare canonical APIs and 397 migration records. No source changes, no tests executed, no findings closed. Initial scan request exceeded tool bounds; smaller request succeeded partially. No deletion or migration authorised.
