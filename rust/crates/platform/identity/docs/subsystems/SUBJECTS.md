# Ownership

This file owns human, service, device, automation and workload principals distinct from economic records. Exact master placement `rust/crates/platform/identity/docs/subsystems/SUBJECTS.md` appears in `rust/crates/platform/identity/PLATFORM-IDENTITY-DESIGN.md` line 2680. Source-level design closure is established by [the owner-local façade](../../src/subjects/mod.rs.md), whose exact child companions are present in the composed preview. This document owns the separate cross-subsystem evidence boundary, not its leaves.

# Does not own

No authentication implementation, credential or secret material, live provider exchange, protected operation, bypass or permission decision. Platform Identity owns operational identity evidence metadata; Domain Identity owns economic subjects, Tenancy membership, Access Control grants and Security independent protective decisions. The underlying record/request/result and source-level module designs retain their respective ownership.

# Invariants

- Cross-subsystem case: Service and human labels same across separate namespaces. Required outcome: Keep typed identities separate.
- Original request and principal identity, source namespace, method and descriptor edition, result stage, opaque owner evidence and scoped context remain independently attributable. A transport acknowledgement or local record result is not general authentication, session, permission or economic state.
- An unresolved outcome after handoff keeps original identity; no new success, replay, rollback or inferred permission. Historical and local evidence do not strengthen current assurance.

# Integration

```text
opaque identity source records and independently reported evidence
    ↓
docs/subsystems/SUBJECTS.md
    ↓
adjacent Platform Identity and external authority reference consumers
```

The interface describes only versioned record references and independent result boundaries, not provider invocation, verification algorithms, authentication flow, secret processing or access-control decisions.

# Scalability

No semantic limit is imposed on legitimate scoped documentary records for human, service, device, automation and workload principals distinct from economic records. Use bounded reference projections, preserve explicit unknown/incomplete coverage and avoid silent truncation.

# Determinism

Pin original request and source identity, recorded revisions, source/descriptor type and owner result state. Equal documentary references produce the same status and evidence associations; later policy or credential editions do not rewrite history.

# Resource safety

Use safe Rust and synthetic, opaque reference fixtures with bounded resources. No real personal data, credential values, token or secret contents, actual identity operation or live external provider access required.

# Errors

Unknown owner result, missing dependency, unsupported descriptor edition, differing scope and explicit owner rejection remain distinct. Do not interpret a missing result as accepted, authenticated, authorized, revoked or restored.

# Serialization

Retain scoped original request/record identity, versioned descriptor and source references, owner result type, evidence status/limitations and recorded/effective date references. Reuse existing approved typed metadata formats without serializing private values or executable authentication messages.

# Testing

Proposed EXT142-10273 (NotRun). Synthetic fixture: Service and human labels same across separate namespaces. Expected: Keep typed identities separate. Check exact record/result references, scope and source editions instead of private values or actual provider operations. No runtime qualification claimed.
