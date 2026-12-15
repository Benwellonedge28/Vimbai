# Master clause reconciliation 100

Baseline: 2d52888d0b9532e0b9586e251aad44dc9bfca575; original ACCOUNTING-DESIGN.md blob 45404e67b84fb97a78f2ea72f032278400e48935. Retrieved character ranges 30001–40000, 40001–50000, 50001–51626. EOF confirmed. Together with batches 098–099 this covers the original text at section level, not a completed merged document.

| Original clause | Controlling disposition | Acceptance evidence |
|---|---|---|
| 5.20 tax disclosures | Accounting financial disclosures; Taxation statutory determinations | Applicable rule and evidence revisions |
| 5.21 payroll | Consume approved remuneration, deductions and contributions; no payroll engine | Same occurrence cannot post twice; settlement distinct from recognition |
| 5.22 equity | Recognise capital, reserves, distributions; ownership register external | Share-class and effective-date evidence; reconcile to ledger |
| 5.23 fund/public sector | Restricted funds, grants, appropriations and commitments as accounting treatments | Conditions and reporting perimeter explicit; no budgeting duplication |
| 5.24 consolidation | Control assessment, alignment, elimination and acquisition treatment | Independent books unchanged; scoped elimination identities; NCI policy explicit |
| 5.25 specialised | Leases, instruments, provisions, borrowing costs, benefits, agriculture, hyperinflation | Selected method and upstream numerical evidence; no copied valuation/actuarial engine |
| 5.26 migration | Opening position, mapping, suspense treatment and cutover | Complete balanced evidence, no duplicate opening, unknown not zero |
| 5.27 corrections | Signed corrective intent linked to original effects | Immutable original, authoritative receipt, materiality and restatement policy |
| 5.28 queries/measures | Financial definitions and interpretation; authoritative retrieval delegated | Typed results, complete snapshot, acyclic definitions, explicit undefined |
| 6 consistency | Shared revision or explicitly stale/partial result | Concurrent commit cannot produce mixed-revision statement |
| 7 scalability | Configurable budgets, streaming, pagination, deterministic processing | No silent truncation; cancellation and resumability |
| 8 governance | Business controls; trusted security decision and workflow evidence | No caller self-authorisation; automation same controls |
| 9 recovery | Resolve uncertain accounting outcome; delegate storage recovery | Retry same identity, no second posting after lost response |
| 10 extensions | Validated treatment and policy extensions | Unknown consumer supported; unknown treatment explicit; no bypass |
| 11 assets/contracts | Accounting-specific schemas only; reuse canonical event and receipt schemas | Version/provenance/licensing and compatibility review |
| 12 tests | Accounting tests and cross-boundary conformance | Actual executed evidence required, not scenario counts |
| 13 migration matrix | Retain all 44 source paths until caller migration proven | Function-level disposition and regression evidence |
| 14 acceptance | Retain all guarantees; include isolation and durability evidence | Real adapter and offline/distributed tests |
| 15 documentation | Per-file contracts with interfaces, invariants, failure and freeze criteria | No readiness from filenames alone |
| 16 sequencing | Fix defects and contracts before migration and extensions | Gate each phase; no premature D4 certification |
| 17 limitations | Update evidence honestly | EOF is not contiguous audit; no production certification |

No upstream Rust files inspected; no repository changes. Original master remains to be physically merged.
