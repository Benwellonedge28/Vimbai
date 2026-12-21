# Ownership

This file owns the downgrade protection contract for Capabilities `security`. The planned target `src/security/downgrade_protection.rs` appears in the [pinned master](../../CAPABILITIES-DESIGN.md) at source line 2085.

Exact owning design pin: [rust/crates/platform/capabilities/CAPABILITIES-DESIGN.md:2085](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/capabilities/CAPABILITIES-DESIGN.md#L2085).

# Does not own

This file does not own Book profiles, identity, access grants, billing, domain execution, financial effects or runtime deployment.

# Invariants

Entitlement, visibility, technical availability and current authority are separately evaluated. Denial, stale evidence or outstanding approval cannot be elevated by a paid plan. For downgrade protection, resolve stable Book/profile and plan edition and effective interval, plus observed decision kind. Never transfer commercial entitlement across Books or treat expiry as revocation of authorized local records.

**File-specific invariant:** An old unsupported capability edition cannot be treated as equivalent to a newer required edition. Preserve recorded historical reference and refuse unsupported current interpretation without changing owner state.

# Integration

```text
separate Monetization facts, access policy and scoped context
   ↓
downgrade protection
   ↓
owning operation's authority check
```

Preserve original scoped source and exact evidence; published plan or descriptor, eligible, authorized, available, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible downgrade protection work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AuthorityDenied`, `EntitlementMissing`, `ApprovalOutstanding`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `book_id`, `subject_ref`, `entitlement_ref`, `authority_ref`, `decision_edition`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [C05](../../CAPABILITIES-ACCEPTANCE-168.md#c05) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Fixture requires edition v3; descriptor v2 is otherwise identical and lacks the mandatory semantics. Outcome Unsupported, prior catalogue and selections unchanged.

Original acceptance trace: `rust/crates/platform/capabilities/CAPABILITIES-ACCEPTANCE-168.md#c05`. This is design qualification only; execution and owner acceptance remain NotRun.
