# Ownership

This file owns acceptance for 788 new Integrations file contracts at `2187ba166dcc30a77bdfd54f24547caff9a3f0cb` and compatibility with existing implementations.

# Does not own

This file does not own ledger posting, Accounting meaning, transport-layer authority, custody, arbitrary remote execution or workflow engines.

# Invariants

[Legacy GraphQL](src/graphql.rs) returns fixture-style mutation success without a Ledger Services receipt. Preserve existing explicit legacy responses. Qualified paths must supply real owner evidence and never promote a canned result into a posted journal, verified source observation or external delivery.

Reconciliation rule: suite cases are restored proposed acceptance, not approval or execution evidence. Pinned source rust/crates/platform/integrations/src/graphql.rs:637 establishes compatibility baseline; all named cases remain NotRun.

# Integration

```text
repository-pinned owner references and isolated synthetic fixtures
   ↓
Integrations qualification and recovery
   ↓
scoped evidence and receiving domain owners
```

Implement scoped types and owner receipts first; then implement verified resume, compatibility projections, separate authority activation and staged cutover.

# Scalability

No semantic limit is imposed on legitimate records. Exercise 501+ authorized fixture entries with scoped budgets and preserve per-account and per-edition evidence.

# Determinism

Freeze source snapshots, scoped identities, exact amounts, policy editions and original operations. Run fail-and-retry cases with expected receipts and cutoffs.

# Resource safety

Use safe Rust and isolated fixture systems. Use synthetic scoped records only. No actual dispatch, live provider contacts, service probes, arbitrary execution or financial effects.

# Errors

Record Pass, Fail, Blocked and NotRun per fixture and backend. Existing tests and structural verification do not qualify new controls.

# Serialization

Fixture evidence carries version, owner source, scoped reference, currency/unit, exact amounts, status and qualifying receipt.

# Testing

File-specific proposed acceptance (NotRun): The legacy response is a local fixture-style result with a constant label. In an isolated adapter fixture return that label without a matching owner receipt; report only the legacy response and no qualified journal effect.

## I01

**NotRun.** A registered connector lacks the requested approved contract edition. Return unsupported without contacting a provider or fabricating results.

## I02

**NotRun.** Three rows include valid amount, checked zero and malformed number. Retain all file references; stage two explicitly and reject only the malformed row without posting.

## I03

**NotRun.** A provider acknowledges a bank file; no Banking statement evidence arrives. Mark transfer accepted, no receipt allocation or ledger posting; reconcile only original operation.

## I04

**NotRun.** A stream loses its reply after page two. Resume at the next unconfirmed range using original identity; repeated page two adds no records, and switched Book scope is rejected.

## I05

**NotRun.** Two tenants have a shared provider label. A response scoped to tenant A cannot enter tenant B, and audit output reveals no other tenant record contents.

## I06

**NotRun.** Legacy GraphQL returns a canned journal-created success. A conformance test with no Ledger Services receipt reports not posted and makes no owner write.
