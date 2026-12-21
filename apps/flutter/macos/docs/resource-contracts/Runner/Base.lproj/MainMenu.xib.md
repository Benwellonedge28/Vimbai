# Ownership

This file owns the macOS native application menu resource and responder-chain bindings to AppDelegate and native AppKit actions.

Pinned source: [apps/flutter/macos/Runner/Base.lproj/MainMenu.xib](https://github.com/Benwellonedge28/Vimbai/blob/fc88623db09c68119755afe82a2b80bc395a4493/apps/flutter/macos/Runner/Base.lproj/MainMenu.xib); SHA-256 `be9e9ef8469d3262370e0f0b855ed163cbf9c8362c59e330b2ffe63b86fa42f4`. This is a documentary contract, not an executable change.

# Does not own

This file does not own Flutter domain operations, financial authorization, clipboard ownership or permission to override platform security.

# Invariants

- Existing XIB binds NSApplication, AppDelegate and native menus/actions including application lifecycle, editing and services. APP_NAME placeholders belong to packaging, not Book identity.
- Resolve selectors and responder targets against current native classes; a menu enabled state does not itself authorize a financial action.
- Preserve native user interface and documented accessibility/keyboard conventions when adapting labels.
- The documentary companion remains in the owning platform resource-contract tree, not inside an asset catalogue or compiler resource directory.

# Integration

```text
AppKit application and responder context
   ↓
MainMenu.xib interface resource
   ↓
native command dispatcher / Flutter host
```

Existing owner contracts: [apps/flutter/macos/macOS-DESIGN.md](https://github.com/Benwellonedge28/Vimbai/blob/fc88623db09c68119755afe82a2b80bc395a4493/apps/flutter/macos/macOS-DESIGN.md).

# Scalability

No semantic limit is imposed on eligible menus, localizations and platform accessibility contexts. Preserve selector identity instead of arbitrarily fixing supported menu count.

# Determinism

Pin XIB and native SDK/class versions; stable selector/target mapping; actual responder availability is runtime observation.

# Resource safety

No sensitive record content or real clipboard values in menu metadata; clipboard actions remain native owner operations.

# Errors

Unresolved selector, missing target class, conflicting shortcuts, invalid resource, disabled responder and host failure are separate.

# Serialization

Preserve XIB object IDs, selector references, menu hierarchy and shortcut metadata; evidence describes resolution results without user data.

# Testing

Proposed acceptance (NotRun): Validate a synthetic missing AppDelegate selector and a legitimate disabled responder; distinguish invalid binding from unavailable native action.

Retain pinned input identity, tool/runtime version, output and disposition; adoption requires independent execution evidence.
