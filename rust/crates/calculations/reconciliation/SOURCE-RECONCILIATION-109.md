# Source reconciliation 109 — complete inventory and manifests

Pinned commit: `77fab4aae4704665ce848f2b9cacdaf500b8b285`. MRM context `26e0d0ee-68b1-4ba3-b5a1-3e4b5e685e7f`. Five inventory pages complete: 227 entries, 32 trees, 195 blobs, 179 Rust files and 16 Cargo manifests. All 16 manifests read to EOF across revisions 108–109.

All packages directly declare Common, serde and serde_json. No direct Domain or Ledger Core dependency declared. Transitive graph and actual usage not verified.

| Package | Additional direct dependency | Blob SHA (newly read manifests) |
|---|---|---|
| cost_accounting | capital_valuation | 241fdc7426734daad051e89a2eeca2d2a2c97dd9 |
| equity_payroll | none | a26c44a252215a097019dcf8a05a51e3d74c31c4 |
| group_accounting | indexmap | 40cb097e96aed4967c50181779f71a9f3b820407 |
| ifrs | none | 5e045d5365d38ea2b6918a244b5d45c16d57232d |
| market_risk | indexmap | 0525bdd7b8566feb20ac4637ad0aecd2a19e1396 |
| performance_measures | indexmap | 253eaf947d5cb764085ad416b3fe3bc6d2affe0a |
| ratios_statements | none | e63b9e05396c26561486e6a0296731a5953d9c2c |
| reporting | indexmap =2.7.1; serde_json preserve_order | 04fc993501caed9689565606ba1917abea3d1318 |
| tax | none | 61e1858eade89e659456248b9ad21fa3f713ba5c |
| tax_reporting | reporting, indexmap | 888d99c57a3312d021b8d43ad4988ab056b009ea |
| treasury_fx | bigdecimal | 86cf823783766e181dfa69ca27abcf9dd431722e |
| variance | none | a4efac10080107be0be603c959d781fff144cdde |

Cost Accounting depends on transitional Capital Valuation; do not retire until actual call sites and equivalent Common APIs are verified. Tax Reporting depends on Reporting; preserve both until consumers migrate. Variance is not currently declared by Cost Accounting. Reporting manifest mentions legacy maturin wheel CI; verify actual workflow before changing dependencies. Five packages use explicit version/edition rather than workspace inheritance (Assurance, Group Accounting, Market Risk, Performance Measures, Tax Reporting). Treasury FX BigDecimal usage requires exactness review, not automatic removal. Serialization usage requires boundary review. No source bodies reviewed in this batch; no tests run; no findings closed. Next: read source bodies and public symbols package by package, beginning Advisory. No repository writes.
