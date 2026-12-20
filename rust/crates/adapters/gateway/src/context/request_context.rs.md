<!-- Context / request context; planned design only, no implementation claimed. -->

# Ownership

This file owns the request context contract for Gateway `context`. The planned target `src/context/request_context.rs` appears in the [pinned master](../../RUST-GATEWAY-DESIGN.md) at source line 1045.

# Does not own

This file does not own identity, membership and role grants, deployment, Wire types, accounting, ledger commits or arbitrary remote execution. No protected effect is executed here.

# Invariants

Authentication, visibility, commercial entitlement and current authorization are separate checks. Public access is explicit and narrowly declared. Use established security interfaces and owner decisions only. For request context, pin exact intended scope, payload and effective edition. Separate draft, scope check, approval, applied state and ownership evidence. The record describes supported shape or a qualified result only. It cannot forward a request, change access, or infer a downstream write.

# Integration

~~~text
independent authentication, access decisions and scoped policy
   ↓
Context / request context
   ↓
authorized request admission
~~~

# Scalability

No semantic limit is imposed on eligible request context work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AuthenticationRequired`, `ScopeDenied`, `ApprovalPending`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `principal_ref`, `book_id`, `authority_revision`, `decision_ref`, `access_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/context/request_context.rs, use an isolated fixture for this contract: For request context, pin exact intended scope, payload and effective edition. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.
