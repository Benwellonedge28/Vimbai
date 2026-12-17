# Consumer dependency reconciliation — Revision 139

## Evidence and scope
Pinned source commit `77fab4aae4704665ce848f2b9cacdaf500b8b285`. Repository Manager literal content search under `rust`, query `calculations/`, first page: 10 entries searched; match `rust/Cargo.toml` blob `b509c6f4df352a5d178b678eb7affce1419792e9`. Continuation cursor `10`; traversal incomplete. Skipped `rust/CALCULATOR-PORT.md` and `rust/Cargo.lock` (search_blob_budget). Workspace reference is not proof of a runtime consumer. No claim of exhaustive search.

## Existing direct internal edges (prior manifest review)
Cost Accounting -> Capital Valuation; Tax Reporting -> Reporting; all sixteen -> Common. Cost Accounting -> Variance is proposed, not existing. Transitive edges and external consumers remain unverified.

## Consumer migration contract
For each of the 16 packages record manifest aliases, feature flags, workspace membership, direct and transitive consumers, Rust imports/reexports, JSON dispatch, FFI/mobile bindings, tests, examples, scripts and documentation. Record pinned commit, path, blob SHA, symbol, call contract, numerical units, precision, errors, replacement and verification status. Search both package names and Rust identifiers; inspect skipped blobs separately. Search all pages, not just first results. Include non-Rust consumers. Distinguish membership, build dependency and actual call sites. Verify same-commit canonical APIs before migration. Keep compatibility wrappers and rollback; no retirement until independent numerical and consumer tests pass and owner approves. No dependency from Calculations to Ledger Core or domains. No Common changes authorised.

## Status
All 179 Rust source files previously retrieved; 16 manifests previously reviewed. External consumer inventory incomplete; 300 findings remain open. No Rust tests executed. Next: continue cursor 10 and targeted manifest/import searches; inspect skipped files; build per-package consumer register. No repository mutation.


## TRUST design upgrade: implementation handoff

Vimbai Common owns exact value and unit semantics. Calculations remains consumer-independent and pure; no calculation result establishes ledger posting, payment or policy approval.

See [repository adoption and verification](../../../../review/BATCH-118-REPOSITORY-ADOPTION.md). The existing design above is retained verbatim. These additions are proposed requirements, not runtime evidence or blanket supersession.
