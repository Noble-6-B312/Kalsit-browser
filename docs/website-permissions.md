# Website permission policy

Status: an explicit per-request consent dialog is implemented for WebKit permission requests. Persistent grants, per-origin permission settings, and a permission-management screen are not implemented.

## Default behavior

A WebKit permission request is never granted automatically by Caldris. Each request is presented in a GTK dialog showing the requesting page's hostname and a human-readable description of the requested capability. The user can allow or deny that individual request.

The request is retained while the dialog is open. Closing the dialog without choosing Allow is treated as denial. The decision is not persisted; a later request requires a new decision.

## Recognized request categories

The current labels cover:
- Geolocation.
- Camera and microphone access, with separate wording when WebKit identifies only one device type.
- Website notifications.
- Pointer lock.
- Clipboard access.
- Device information.
- Cross-site website data access.
- Protected-media key systems.
- WebXR sessions.

Unknown request types use a generic protected-feature description and still require explicit user action. No permission type is silently allowlisted.

## Security boundaries

- Permission prompts are attached to each WebView, including related popup tabs.
- The prompt displays only the parsed hostname, not the full URL or query string.
- A permission decision applies only to the current request; it is not a persistent origin grant.
- WebKit remains responsible for the underlying permission request and its implementation-specific checks.
- The browser does not attempt to access camera, microphone, location, or other device data itself.

## Not yet implemented

- A persistent per-origin permission store.
- A settings page to inspect, revoke, or reset grants.
- Fine-grained separate camera and microphone controls in the dialog.
- Dedicated manual tests for permission requests on Debian/KDE/Wayland.

Do not add persistent grants until origin identity, storage lifecycle, private browsing behavior, and revocation semantics are designed and tested.

## API references

- WebKitGTK 6.0 permission request interface: https://webkitgtk.org/reference/webkitgtk/6.0/iface.PermissionRequest.html
- WebKitGTK 6.0 WebView permission-request signal: https://webkitgtk.org/reference/webkitgtk/6.0/signal.WebView.permission-request.html
- Rust `webkit6` 0.6.1 permission request API: https://docs.rs/webkit6/0.6.1/webkit6/prelude/trait.PermissionRequestExt.html
