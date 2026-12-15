# Batch 076 — account identity and closing semantics

Pinned commit: `2d52888d0b9532e0b9586e251aad44dc9bfca575`.

## Source evidence
- chart.rs, offset 18001 to EOF 21715, blob 89dd720a678bd1a762a932e4afd01690a7390c31: tests preserve renamed sales accounts and legacy name-based resolution; duplicate and unknown roles refused. Preserve scoped uniqueness and introduce validated extensible role definitions. Legacy ambiguous matches must require review, not silently select.
- standards.rs, offset 31001 to EOF 32553, blob e9d3c383d375815a9db61c4bd7807cfec0b557d6: tests expect deletion of prior policy for same area/framework; mapping takes framework from path; absent policy refused. Replace deletion with immutable effective revisions and atomic activation. Preserve explicit framework binding and missing-policy outcome.
- year_end_close.rs, offset 11501 to 18000, blob 647de253e1163580812aed6d39754cbb8cb97703: tests preserve 1000 revenue minus 300 cost = 700 retained earnings, loss 300 debits equity, next-year entry date, unchanged receivable and bank. Trial balance test accepts absent balanced field; require explicit authoritative integrity outcome. Closing transfer must not contaminate next fiscal interval operating performance. Next offset 18001.

## Contract
Accounting owns financial purpose, policy selection and closing treatment. Ledger Services resolves registered accounts and authoritative snapshots; Core validates effects; adapter commits with durable receipt and expected revisions. Common calendar and exact Money contracts remain authoritative. No upstream implementation inspection or changes. Role extension is scoped, versioned and validated, never consumer dispatch. Preserve legacy API via explicit compatibility mapping. Closing identity binds fiscal interval, framework, scope, snapshot and policy; equivalent retry returns original receipt; late adjustments use linked correction decisions. Reports distinguish ordinary movements, closing transfers and restatements. No claim of executed tests or adapter atomicity.
