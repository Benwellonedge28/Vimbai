# Ownership

This file owns the native iOS main storyboard binding the initial FlutterViewController.

Pinned source: [apps/flutter/ios/Runner/Base.lproj/Main.storyboard](https://github.com/Benwellonedge28/Vimbai/blob/fc88623db09c68119755afe82a2b80bc395a4493/apps/flutter/ios/Runner/Base.lproj/Main.storyboard); SHA-256 `fd367b6c43006d61b730f674970dd48b9f662c8f2264e52ffc1558102a2c9f2d`. This is a documentary contract, not an executable change.

# Does not own

This file does not own Flutter routes, Book selection, identity, business logic or durable posting.

# Invariants

- Info.plist declares Main. Initial controller has customClass FlutterViewController, and its view is a native host rather than another business interface.
- Preserve the binding and layout guides with application lifecycle; host creation is not authenticated or ready-to-write evidence.
- The documentary companion remains in the owning platform resource-contract tree, not inside an asset catalogue or compiler resource directory.

# Integration

```text
iOS app lifecycle and Info.plist main resource
   ↓
Main storyboard / FlutterViewController binding
   ↓
Flutter host initialization
```

Existing owner contracts: [apps/flutter/ios/IOS-DESIGN.md](https://github.com/Benwellonedge28/Vimbai/blob/fc88623db09c68119755afe82a2b80bc395a4493/apps/flutter/ios/IOS-DESIGN.md); [apps/flutter/ios/Runner/Info.plist.md](https://github.com/Benwellonedge28/Vimbai/blob/fc88623db09c68119755afe82a2b80bc395a4493/apps/flutter/ios/Runner/Info.plist.md).

# Scalability

No semantic limit is imposed on eligible device sizes, orientations and native lifecycle events. Use host layout and bounded lifecycle resources.

# Determinism

Pin scene/controller IDs, class binding, SDK and native app edition; measure startup separately.

# Resource safety

Keep storyboard private-data-free; native view creation must not request financial operations or credentials.

# Errors

Missing initial controller, unresolved class, invalid storyboard, host initialization failure and cancelled lifecycle are distinct.

# Serialization

Preserve XML references and class identity; evidence contains resource digest, SDK, initialization disposition, no customer data.

# Testing

Proposed acceptance (NotRun): Replace FlutterViewController with a synthetic unresolved class in an isolated fixture; compile/load failure must not be reported as an available Book surface.

Retain pinned input identity, tool/runtime version, output and disposition; adoption requires independent execution evidence.
