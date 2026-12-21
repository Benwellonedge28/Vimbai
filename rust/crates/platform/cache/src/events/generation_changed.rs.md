# Ownership

This file owns the generation changed contract for Cache `events`. The planned target `src/events/generation_changed.rs` appears in the [pinned master](../../CACHE-DESIGN.md) at source line 1977.

# Does not own

This file does not own source records, Book permissions, Accounting values, subscription decisions, reference semantics, business commits or authority grants.

# Invariants

Cached balance, entitlement and alert resolution never establish owner state. Negative results require an explicit source basis, and search cannot leak protected presence after revocation. For generation changed, carry edition or generation, the effective and observed cutoffs and the applicable policy. A late or expired value cannot silently replace the eligible revision.

# Integration

```text
independently qualified semantic records and disclosure policy
   ↓
generation changed
   ↓
scoped consumers and owner evidence lookup
```

Preserve original scoped source and exact evidence; observed, qualified, cached or staged, active, and independently authoritative are distinct.

# Scalability

No semantic limit is imposed on eligible generation changed work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EvidenceUnqualified`, `AccessRevoked`, `NegativeBasisUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `evidence_kind`, `source_ref`, `policy_edition`, `projection_version`, `commit_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [C05](../../CACHE-ACCEPTANCE-170.md#c05) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

## Module-specific acceptance gate

[Exact owning implementation layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/cache/CACHE-DESIGN.md#L1977). This file documents a planned module, not current runtime behavior. Extend [C05](../../CACHE-ACCEPTANCE-170.md#c05) with an isolated synthetic fixture:

Apply generation 7 to 8 for one namespace and require event with exact old/new pair and scope. A rejected stale transition emits no success event, a repeated receipt creates no second logical change, and other namespaces remain unchanged. As in C05, this cache event cannot attest settlement or entitlement; a stale paid label does not qualify an owner effect.

**NotRun.** Record the frozen input and result and verify that unrelated owners remain unchanged.
