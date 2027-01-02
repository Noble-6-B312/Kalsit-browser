# Content-blocking integration research

## Decision

Use Brave's `adblock-rust` as the leading candidate for parsing and translating standard filter rules, and WebKitGTK's native content-filter pipeline as the first application path. This is a research decision only: no dependency or runtime feature has been added yet.

- Brave library: https://github.com/brave/adblock-rust
- Rust API: https://docs.rs/adblock/
- WebKitGTK Rust bindings: https://docs.rs/webkit6/0.6.1/webkit6/

## What is confirmed in the current crate APIs

### adblock-rust

The crate's optional `content-blocking` feature exposes `FilterSet::into_content_blocking`.

- Create a `FilterSet` with debug information enabled; conversion fails if debug mode was not enabled.
- Add complete list text with `FilterSet::add_filter_list`.
- Conversion returns a vector of `CbRule` values and the original filter-line strings that were successfully converted.
- `CbRule` and its nested types implement Serde serialization, so the rules can be serialized to JSON.
- The returned successful-line list supports aggregate conversion coverage, but it is not a complete per-line diagnostic report. Lines absent from that list may be comments, malformed, unsupported, duplicates, or otherwise not represented. Do not label every unreturned line as a specific unsupported rule.

### Licensing

The upstream repository's current `LICENSE` file and crate manifest identify `adblock-rust` as **MPL-2.0**. This is a file-level copyleft license: source files that constitute covered software and modifications to those covered files carry MPL obligations, while a larger work may combine separate files under other terms if the MPL conditions are met.

Before shipping it, retain the upstream license and notices, document the dependency and its source, and review the exact dependency tree and distribution packaging. This does not decide Rhovian's own project license; that remains undecided. Do not copy upstream source files into Rhovian without preserving the required notices.

### WebKitGTK / webkit6 0.6.1

The pinned Rust binding documents the needed pieces:

- `UserContentFilterStore::new(storage_path)`
- `UserContentFilterStore::save_future(identifier, source)`
- `UserContentFilterStore::load_future(identifier)`
- `UserContentManager::new()`
- `UserContentManager::add_filter(&filter)`
- `WebView::builder().user_content_manager(&manager)`

The store saves/compiles JSON content-filter rule sets and loads compiled filters; a loaded filter can be attached to a content manager. Store and manager APIs are available in the exact `webkit6 0.6.1` crate version used by this repository.

The remaining critical uncertainty is behavioral compatibility: Brave's converter documents Apple's Safari content-blocking representation, while WebKitGTK documents its own JSON content-filter rule-set format. They appear intended to interoperate, but Rhovian must prove that by importing a tiny generated rule set into the actual Debian 13 WebKitGTK runtime. API presence alone is not proof that the formats or every rule semantic match.

## Known conversion limitations

The converter explicitly rejects or cannot represent several rule families, including:

- Network redirects / resource replacements.
- Generic-hide network options.
- CSP rules.
- `removeparam` rules.
- Full regular expressions outside the supported subset.
- Procedural cosmetic filters.
- Scriptlet injections such as `##+js(...)`.
- Cosmetic rules with custom actions such as `:style(...)`.
- Cosmetic rules using entity domains such as `google.*`.
- Some domain aliases and unsupported resource-type combinations.

Some unsupported options can be dropped when a rule also contains supported options. Therefore a rule's presence in the converted output does not necessarily mean every original option survived unchanged.

The converter also inserts an approximation for first-party document behavior because the target content-blocking format cannot express the exact ABP semantics. This must be covered by tests to ensure ordinary navigation is never blocked accidentally.

## Native content-filter path: why it is the preferred experiment

WebKit's content-filter pipeline is not a UI-side request callback. WebKit compiles a JSON rule set into an internal efficient representation and evaluates it in its resource-loading path. Its documented design also supports CSS injection for cosmetic rules. This avoids making Rhovian classify every request in application code and avoids the unsafe web-process callback discussed below.

The JSON model has ordered rules. Actions are evaluated in order, and `ignore-previous-rules` can cancel earlier actions in the same content-blocking rule set. This ordering has architectural consequences:

- Prefer one combined rule set for the enabled lists and browser-owned exceptions, rather than several independently attached filters whose cross-filter precedence has not been established.
- Preserve the order emitted by `adblock-rust`; do not sort rules alphabetically or group them by type.
- Record the order and source list of each test rule in fixtures.
- Test allow/exception rules, first-party document handling, and cosmetic selectors together; isolated rule tests are insufficient.
- A per-site protection bypass may be expressible as a carefully placed domain-scoped `ignore-previous-rules` rule, but this is only a candidate. Verify its exact scope and interaction with cosmetic rules in WebKitGTK before promising per-site controls.
- To update rules safely, compile a complete replacement filter first. Only after compilation succeeds should the active filter be replaced; retain the previous filter on failure.

The WebKit documentation describes triggers for URL, resource type, load type, and document domain, and explicitly warns that overly broad patterns can have unintended effects. The exact resource-type vocabulary and behavior must be checked against the WebKitGTK runtime packaged by Debian 13; do not blindly assume every newer Safari resource type is accepted by every WebKitGTK release.

References:
- WebKit content blocker architecture and ordered rules: https://webkit.org/blog/3476/content-blockers-first-look/
- WebKitGTK filter store and JSON import: https://webkitgtk.org/reference/webkit2gtk/2.36.6/WebKitUserContentFilterStore.html
- Current Rust manager API, including filter removal: https://docs.rs/webkit6/0.6.1/webkit6/struct.UserContentManager.html

## Alternative path: WebKit web-process extension

A request-level interception hook exists in WebKit's C API, and a separate Rust binding crate exposes a wrapper for it. However, the currently published Rust crate is `webkit-web-process-extension6 0.6.0` (not 0.6.1), and the generated callback has a nullability mismatch described below. This is research only, not an approved integration path.

The WebKit signal is emitted immediately before a request is sent. A handler can modify the request or cancel it. It is emitted again for redirects, with the previous response supplied as context. This is a request interception point inside the web process. It is not needed for the preferred native content-filter path, which performs matching inside WebKit's own resource-loading pipeline.

The Rust extension bindings document the required loading model:

- Build a loadable WebKit web-process extension module.
- Export the WebKit extension initialization function.
- Connect to each new page and register its `send-request` handler.
- Configure the extension directory on the `WebContext` before pages are loaded.
- Use the WebContext extension-initialization signal at the documented point in startup.

In theory, a request hook could call `adblock-rust` directly instead of translating network rules into Apple's content-blocking format. In practice, the current callback does not yet provide a safe or proven mapping for the request context that `adblock-rust` requires. Do not assume this route can deliver full matching until both the pointer-safety and context-mapping blockers are resolved. Cosmetic rules, scriptlets, redirects/resource replacements, CSP, and browser-specific behavior would still need separate analysis and tests.

Important implementation risks:

- The extension is a separately loaded binary module, so packaging, ABI compatibility, installation paths, and process startup become part of the browser.
- Filter data must reach the web process safely and consistently. Avoid reparsing large lists for every page or request.
- The callback must remain fast and deterministic; do not perform network I/O or blocking database work in it.
- Request matching needs the correct top-level site, request URL, resource type, initiator, and redirect context. Incorrect context can create false positives or allow rules that should block.
- Confirm nullability and ownership of the generated Rust callback parameters against the C API before relying on redirect-response data.
- Keep a fail-safe path: extension startup or filter errors must not make ordinary browsing unusable.

Therefore, keep the native WebKit content-filter route as the simpler baseline and evaluate the extension route in a separate experiment. Do not add this crate to the main application or create the extension binary until the minimal prototype can demonstrate correct blocking and exceptions.

## Web-process extension: API and binding audit

The relevant Rust crate currently published on docs.rs is `webkit-web-process-extension6 0.6.0`, not 0.6.1. Its dependency family uses gtk4 0.11, glib 0.22, gio 0.22, and JavaScriptCore 0.6, which is broadly aligned with the repository's `webkit6 0.6.1` stack. Exact Cargo resolution and runtime compatibility remain untested.

The C API declares the `send-request` signal's `redirected_response` parameter as nullable: it is `NULL` for a request that is not the result of a redirect. The generated Rust binding currently exposes `connect_send_request` with a non-optional `&URIResponse` and its trampoline passes the raw pointer directly to `from_glib_borrow` without a null check. That is a binding-level safety defect for the documented C contract: a null pointer must not be turned into a Rust reference.

**Do not call the generated `connect_send_request` wrapper in Rhovian as it currently stands.** Before this route can be used, one of the following must happen:

1. The upstream Rust binding is corrected to expose `Option<&URIResponse>` and the fix is released; or
2. Rhovian implements and audits a minimal lower-level signal adapter that checks the raw pointer for null before constructing any Rust wrapper.

The second option requires carefully reviewed unsafe FFI code and tests for both ordinary requests (null redirect response) and redirects (non-null response). Do not work around this by assuming every request is a redirect or by dereferencing the pointer unconditionally.

There is a separate long-term maintenance concern: WebKitGTK's migration documentation warns that the web-process API may be removed in the future. Current API availability does not guarantee long-term API stability.

Consequences for Rhovian:

- Treat the web-process extension as an optional experiment, not a core architectural dependency.
- Do not make browser startup or ordinary navigation depend on the extension loading successfully.
- Keep the native content-filter path as the first integration candidate, subject to compatibility testing.
- Before adopting the extension, check the exact WebKitGTK version shipped by Debian 13 and its support policy; test the extension on that runtime.
- Reassess the design whenever WebKitGTK publishes a migration/deprecation change affecting the web-process API.
- If the API is removed or becomes unsupported, Rhovian must still launch and browse normally; only the experimental advanced-blocking path may be unavailable.

References:
- C signal contract: https://webkitgtk.org/reference/webkitgtk-web-process-extension/stable/signal.WebPage.send-request.html
- Generated Rust callback signature and trampoline: https://docs.rs/webkit-web-process-extension6/latest/src/webkit_web_process_extension6/auto/web_page.rs.html
- Crate version and dependencies: https://docs.rs/crate/webkit-web-process-extension6/latest/source/Cargo.toml
- WebKitGTK migration warning: https://github.com/WebKit/WebKit/blob/main/Source/WebKit/gtk/migrating-to-webkitgtk-6.0.md

## Request-context gap in the web-process extension

There is a second blocker beyond the nullable-pointer defect: the public `send-request` signal exposes a `WebPage`, the outgoing `URIRequest`, and an optional previous response for redirects. It does not directly provide an explicit adblock resource type or the initiating frame/document URL for each resource.

By contrast, `adblock-rust`'s `Request::new(url, source_url, request_type, method)` needs the request URL, source URL, resource type, and method to construct matching context. Its engine then evaluates network rules against that context. Treating every request as `Other`, or using only the top-level page URL as the source for every frame, is not an acceptable substitute: it can misclassify script, image, stylesheet, fetch, iframe, websocket, and nested-frame requests, producing both false positives and missed blocks.

Possible request headers may provide hints in some cases, but Rhovian has not established that WebKit supplies a complete, stable, trustworthy mapping for every resource class and frame context. Do not infer correctness from a few happy-path tests.

**Conclusion:** even after fixing the Rust nullability bug, the current extension callback is not yet a proven adapter for the full `adblock-rust` request model. It remains blocked until a reliable mapping is demonstrated for request type, initiator/source URL, party context, method, and redirects. If any required context is unavailable or ambiguous, the safe behavior is to allow the request rather than guess and break a page.

References:
- WebKit signal arguments: https://webkitgtk.org/reference/webkitgtk-web-process-extension/stable/signal.WebPage.send-request.html
- adblock-rust Request constructor and fields: https://docs.rs/adblock/latest/adblock/request/struct.Request.html
- adblock-rust Engine network matching: https://docs.rs/adblock/latest/adblock/struct.Engine.html


## UserContentManager lifecycle: confirmed API, unresolved live-update behavior

The pinned Rust bindings expose `add_filter`, `remove_filter`, `remove_filter_by_id`, and `remove_all_filters` on `UserContentManager`. WebKit's C API documents that a filter can be reused across multiple managers and that filters are added to or removed from the manager's content-rule controller.

What this confirms:
- A manager can hold content filters and exposes explicit removal operations.
- The same loaded filter object can be shared with multiple managers.
- Rhovian can construct a manager with one compiled generation and pass it to a WebView.

What the API documentation does **not** establish:
- The precedence or composition semantics when multiple independent filters are attached.
- Whether adding/removing a filter changes resource decisions for already-loaded documents, in-flight requests, or only later navigations.
- Whether replacing filters is atomic from the perspective of every existing WebView.

Therefore the conservative design remains:
1. Compile one combined rule set per generation; do not split one logical list set across multiple manager filters.
2. Attach exactly one active generation when constructing a WebView.
3. Treat live replacement for existing WebViews as unproven. Until runtime tests establish otherwise, switch generations through a controlled WebView reload/recreation path rather than claiming an atomic hot swap.
4. Keep the previous compiled generation on disk until every live view has moved to the new generation and the new generation has survived restart validation.
5. Test add/remove behavior with a page that keeps issuing controlled requests, including a request already in flight, then navigate again and compare the observed generation.

Do not infer that a successful `add_filter` or `remove_filter` call proves that all existing page contexts immediately use the new rules.

References:
- Rust `UserContentManager` 0.6.1 API: https://docs.rs/webkit6/0.6.1/webkit6/struct.UserContentManager.html
- WebKitGTK 6.0 `add_filter`: https://webkitgtk.org/reference/webkitgtk/6.0/method.UserContentManager.add_filter.html
- WebKitGTK 6.0 `remove_filter`: https://webkitgtk.org/reference/webkitgtk/6.0/method.UserContentManager.remove_filter.html

## Proposed minimal integration spike

Do this in an isolated test target or temporary branch, not in the main browser startup path:

1. Use a tiny local test list containing one known third-party network block, one exception, and one cosmetic selector rule.
2. Parse it with `FilterSet::new(true)` and `add_filter_list`, enabling only the `content-blocking` Cargo feature.
3. Convert it with `into_content_blocking` and serialize the returned rules to JSON.
4. Create a WebKit `UserContentFilterStore` in a temporary test directory.
5. Save the JSON asynchronously, load the compiled filter, create a `UserContentManager`, attach the filter, and construct a test `WebView` using that manager.
6. Load a local test page that requests a controlled local third-party resource. Verify that the request is blocked while the page itself still renders.
7. Verify that the exception allows the intended resource and that the cosmetic selector hides only its target element.
8. Repeat with malformed JSON and a failed conversion; the previously working filter must remain usable.

Do not download public filter lists in this first spike. A deterministic local fixture is easier to debug and does not create hidden network activity.

## Compatibility strategy

The first public blocker should use conservative, maintained lists and only rules proven to work in WebKit. Do not promise full Brave or uBlock Origin parity.

Required controls before default-on release:

- Global protection switch.
- Per-site protection switch / allowlist.
- Clear indication when protection is disabled for the current site.
- Safe filter updates: compile the replacement first, then swap; retain the last working filter on failure.
- Filter-list source and update schedule visible and configurable.
- Regression tests for false positives on authentication, media, uploads, downloads, embedded widgets, and major web applications.

A site-level allowlist should disable the browser's content filter for that origin, not rewrite or spoof page content. Exact runtime handling must be validated against WebKit's filter scope and lifecycle.

## What not to do

- Do not add a second browser engine.
- Do not build a custom network interception proxy as the first solution.
- Do not inject arbitrary scriptlets to compensate for conversion gaps.
- Do not silently count unconverted lines as supported.
- Do not claim the same blocking coverage as Brave.
- Do not add `adblock` to the main `Cargo.toml` until the isolated integration spike succeeds.

## What can actually be reused from Brave Shields

“Shields” is not one portable library. It is a product layer that combines several independent mechanisms, some tied to Chromium/Brave internals. Kalsit should reuse the portable engine and independently implement only the protections that WebKitGTK can support safely.

### Reuse directly: adblock-rust

- The standalone Rust crate `adblock` is the engine used by Brave's native blocker. It supports network matching, cosmetic filtering, resource replacements, Hosts syntax and uBlock Origin extensions. Its current upstream package is version 0.14.0, edition 2024, and declares MPL-2.0.
- The crate can be integrated as a normal Rust dependency; it does not require Chromium, Blink, CXX or Brave's browser core. Kalsit must still review the resolved dependency tree, preserve MPL notices and make the corresponding covered source available when distributing the executable.
- Reuse the engine/parser and its conversion support; do not copy Brave's C++/CXX wrapper, Chromium services, browser UI, or internal profile/network plumbing.
- Filter-list data is a separate licensing and maintenance question. A permissive engine license does not grant rights to redistribute every list. Keep list source, license, update policy and enabled status explicit.

### Reimplement with WebKitGTK / Kalsit

| Shields capability | Kalsit path | Decision |
|---|---|---|
| Network ad/tracker filtering | `adblock-rust` → WebKit content-blocking JSON → `UserContentFilterStore` / `UserContentManager` | Leading implementation path; prove rule compatibility on Debian 13 first. |
| Cosmetic hiding | Supported cosmetic rules converted by `adblock-rust` and applied by WebKit content filters | Separate test and coverage report; no scriptlets assumed. |
| Per-site controls / blocked count | Kalsit's own origin policy and request/filter diagnostics | Reimplement; not portable from Brave's browser UI. |
| Third-party cookies / tracking | WebKit ITP and `NetworkSession` policy | ITP is already explicitly enabled for normal and ephemeral sessions; test real sites before adding another cookie layer. |
| Fingerprinting protection | WebKit-supported settings plus narrowly scoped Kalsit policy, if available | Research separately. Brave's API randomization and Chromium patches are not drop-in components. |
| HTTPS upgrades | WebKit/network stack and Kalsit navigation policy | Audit existing HSTS/upgrade behavior before implementing another layer. |
| Phishing / malware | Existing local `ThreatRuntime` and navigation guard | Separate from adblock. Do not duplicate its feed or confuse its status with ad/tracker protection. |
| Resource replacement, scriptlets, CSP, query cleanup, bounce tracking | Browser-specific logic or engine extensions | Defer until a concrete WebKit-compatible design and tests exist. |

Brave's own Shields description groups ad/tracker blocking, storage/cookie controls and fingerprinting under one user-facing panel, but those controls do not imply a shared implementation. Its desktop feature matrix also includes per-site switches; Kalsit should copy the clarity of the control model, not the Chromium-specific implementation.

### Current Kalsit baseline

- `profile::create_persistent_session` and `create_ephemeral_session` explicitly enable WebKit ITP. This is an existing tracking-protection layer, not an ad blocker and not proof that every tracker is blocked.
- `ThreatRuntime` loads and exposes a locally verified threat list for dangerous navigation destinations. That work is not a network request filter for ads or analytics.
- There is no `adblock` dependency, compiled WebKit content filter, downloaded ad list or Shields-style per-site adblock control in the current runtime.

### Decision

Adopt `adblock-rust` as the leading reusable engine candidate under MPL-2.0, but keep the already documented native WebKit content-filter experiment as the first integration route. Do not import Brave's browser core or build a custom request proxy. Do not claim “Brave Shields parity”. The first milestone is a deterministic local fixture proving network block + exception + document navigation + cosmetic selector on the actual Debian 13 WebKitGTK 2.54.5 runtime.

## Current status

Research and documentation only. No blocker code, Cargo dependency, downloaded list, or WebKit filter has been added. No build or runtime test has been performed. GitHub Actions remains off-limits while the user's quota is exhausted.

## Rule-count ceiling and production precedent

A review of Brave's own WebKit content-blocking integration found a concrete implementation detail: Brave defines `MAX_CB_LIST_SIZE` as 150,000, with a source comment tying that value to WebKit's `ContentExtensionParser.cpp` `maxRuleCount`. Brave truncates an oversized converted set before serialization and explicitly preserves the final first-party-document exception rule.

This is useful evidence of a practical WebKit ceiling, but Rhovian must treat it carefully:

- Do not assume 150,000 is a timeless public API guarantee. It is a limit observed in the referenced WebKit parser and Brave integration; the Debian 13 runtime remains authoritative.
- Do not silently truncate a filter list. Truncation can remove exceptions or change effective behavior even if the JSON still compiles.
- Before accepting a generated set, check its rule count against a conservative configured ceiling and report the result to the user.
- If the set exceeds the ceiling, keep the previous working filter and explain that the new set was not activated. Do not publish partial protection as if the complete list were enabled.
- Preserve the converter's final first-party document exception when measuring or inspecting output; do not identify it only by assuming it is always the last item without verifying the converter version and output.

Brave's inspected integration also passes `RuleTypes::NetworkOnly` to `FilterSet::add_filter_list`. This is a production precedent for keeping network conversion distinct from cosmetic filtering; it is not evidence that Brave's WebKit integration converts or applies the complete cosmetic rule set through the same path.

For Rhovian, keep the initial spike split into two independently measured cases:

1. **Network-only fixture:** one third-party block, one exception, and one first-party document navigation case.
2. **Cosmetic fixture:** one simple supported selector, tested separately for main documents and nested frames.

Only combine the paths after both compile and behave correctly on the target WebKitGTK runtime. Report network and cosmetic coverage separately; never combine their counts into a misleading single "supported rules" number.

Reference:
- Brave's WebKit conversion wrapper, including `RuleTypes::NetworkOnly` and the 150,000-rule ceiling: https://fossies.org/linux/brave-core/components/brave_shields/core/common/adblock/rs/src/engine.rs
- adblock-rust content-blocking conversion implementation: https://github.com/brave/adblock-rust/blob/master/src/content_blocking.rs

## Safe filter updates: versioned identifiers and recovery

A critical detail of the WebKit store API affects update design: saving a filter with an identifier that has been used before replaces the previously saved filter for that same identifier. Therefore, never compile an update over the identifier currently used by the active filter if the previous working version must remain recoverable.

Use immutable, versioned identifiers for compiled generations, for example `filters-<generation-id>`. The exact generation identifier should be derived from stable input metadata (such as the normalized rule-set digest and converter/build version), not from the wall clock alone.

Recommended update lifecycle:

1. Keep the currently active compiled filter under its own immutable identifier.
2. Parse and convert the complete candidate rule set without touching the active filter.
3. Validate conversion output, rule count, required final exceptions, and JSON serialization.
4. Save/compile the candidate under a new identifier that has never been used for another generation.
5. Load the candidate back from the store. A successful save alone is not enough; verify that loading succeeds.
6. Attach the candidate to the intended content manager and verify the active transition using the actual WebKitGTK runtime. Do not assume that attaching a new filter and removing the old one is an atomic transaction.
7. Persist the selected generation in a small browser-owned active-generation manifest using a crash-safe write pattern (write temporary file, flush/sync as supported, then rename). Keep the previous generation recorded as a recovery candidate until the new generation has survived restart validation.
8. Only after the new generation is selected and recoverable may old inactive generations be garbage-collected. Retain at least the current generation and one known-good previous generation.

Startup recovery:

- Read and validate the active-generation manifest.
- Load the selected compiled filter. If it is missing or cannot be loaded, try the recorded previous known-good generation.
- If neither can be loaded, start browsing with content blocking disabled and show a clear status; never prevent the browser from launching.
- Do not silently activate an arbitrary leftover generation merely because it exists in the store.
- Clean orphaned generations only after the active and recovery generations have been identified and loaded successfully.

Failure handling:

- Parse, conversion, rule-limit, serialization, save, load, attach, or manifest-write failure must leave the previous generation selected.
- A crash between candidate compilation and activation may leave an orphaned candidate; startup recovery must ignore it unless the manifest selects it.
- A crash during manifest replacement must leave either the old or new complete manifest, not a partially written one. Confirm the exact filesystem durability behavior on Debian before claiming power-loss guarantees.
- Do not remove the old filter from a manager until the candidate is demonstrably usable. If WebKit does not provide a safe attach/replace sequence for the desired lifecycle, prefer a controlled reload/recreation of affected WebViews over pretending the operation is atomic.

The WebKit store is an implementation-managed compiled-filter store, not a general transactional database. Keep Rhovian's small manifest as the source of truth for generation selection; do not inspect or modify WebKit's private on-disk compiled files directly.

References:
- WebKitGTK 6.0 `UserContentFilterStore.save`: reusing an identifier replaces the previously saved filter: https://fossies.org/linux/webkitgtk/Documentation/webkitgtk-6.0/method.UserContentFilterStore.save.html
- WebKitGTK 6.0 store API: identifiers can be listed, loaded, and removed through the store: https://fossies.org/linux/webkitgtk/Documentation/webkitgtk-6.0/class.UserContentFilterStore.html
- Rust binding API family: https://docs.rs/webkit6/0.6.1/webkit6/struct.UserContentFilterStore.html

This is a design proposal, not an implementation. The exact manager transition, restart recovery, and filesystem durability behavior still require a local Debian 13 test.



## Isolated Debian compatibility spike

A runnable experiment now lives at `experiments/adblock-webkit-spike/`. It is deliberately separate from the browser's root manifest and uses pinned `adblock = 0.14.0` (with `content-blocking`) and `webkit6 = 0.6.1`.

The fixture has four rule cases:

1. A broad loopback-host block rule, with the converter's generated first-party-document exception expected to preserve the main `/index.html` navigation.
2. An explicit exception for `/allowed.js`, which must reach the fixture server.
3. A blocked `/blocked.js`, which must not reach the fixture server.
4. A cosmetic rule for `.ad-slot`; the page reports its computed `display` value to the local server, which must receive `/result?display=none`.

All HTTP traffic is confined to a temporary server bound to `127.0.0.1`; no remote filter lists or external hosts are contacted. The experiment saves and reloads the converted JSON through `UserContentFilterStore`, then attaches the loaded filter to a `UserContentManager`.

Run it from the repository root:

```sh
cargo run --manifest-path experiments/adblock-webkit-spike/Cargo.toml
```

**Status: implementation written, runtime validation pending.** A dedicated GitHub Actions workflow now builds and runs this fixture in a Debian Trixie container with GTK/WebKitGTK and Xvfb when the spike changes on the consolidation branch. The presence of the APIs in the published Rust bindings and the upstream converter is not proof that the generated JSON is accepted or that the four behaviors work. Do not add the dependency to the browser or enable production protection until the fixture reports PASS. The spike is a compatibility test, not the production adblock engine or a full Shields implementation.


### Primer resultado CI y corrección

La primera ejecución del workflow (`53331955714`) se detuvo en compilación: `webkit6 0.6.1` referencia `gtk::Accessible`, que requiere habilitar `gtk4/v4_10`. El spike se ha alineado con el feature flag que ya usa el navegador principal. La siguiente ejecución debe confirmar que la compilación continúa y, después, ejecutar la fixture. Este ajuste solo afecta al crate aislado.


### Segundo resultado CI — entorno de pantalla

La ejecución `53332264902` compiló correctamente el spike, pero no inició la fixture: `xvfb-run` terminó con `xauth command not found`. El fallo pertenece al contenedor de CI, porque se instaló `xvfb` sin su dependencia auxiliar `xauth`. El workflow incorpora ahora ambos paquetes. Esto no demuestra todavía que WebKit acepte el filtro ni que funcionen bloqueo, excepción y regla cosmética; el motor sigue sin aprobarse hasta que la fixture pase.


### Tercera ejecución CI — excepciones y puerto efímero

La ejecución `53332807788` compiló y arrancó WebKit, y el servidor recibió el documento `/index.html`, pero no las solicitudes de scripts ni el reporte cosmético. El diagnóstico de la fixture es que el servidor asigna un puerto efímero: las excepciones anteriores colocaban la ruta inmediatamente después de `^`, sin contemplar `:<puerto>`. La regla de bloqueo del host sí alcanzaba los subrecursos, incluidos los que debían exceptuarse.

Se amplían las excepciones a `@@||127.0.0.1^*/allowed.js` y `@@||127.0.0.1^*/result`. Esto mantiene bloqueado `/blocked.js` y permite que las excepciones atraviesen el puerto variable. Es una hipótesis corregida en la fixture, todavía pendiente de CI; no se declara aprobado el motor ni el filtro cosmético.


## CI follow-up — converted-rule diagnostics

The fourth CI run (`53333281780`) compiled and launched WebKit, but the fixture again observed only the main `/index.html` request. The widened port exceptions did not resolve the missing subresource/cosmetic requests. This is not enough evidence to blame WebKit or the exception syntax. The next isolated diagnostic prints both the converter's accepted source lines and the exact serialized content-blocking JSON passed to `UserContentFilterStore`. Inspect that output before changing filter rules or integrating the engine. The adblock backend remains unapproved.


## CI follow-up — explicit port wildcard

The fifth CI run (`53334933675`) compiled, but the fixture still failed. Its generated JSON exposed the issue: `^*` became a regex containing an escaped literal caret (`\\^`), not a separator followed by a wildcard. The test exceptions now use an explicit colon and wildcard (`@@||127.0.0.1:*/*allowed.js` and `@@||127.0.0.1:*/*result*`) so the dynamic port is matched without relying on the converted caret semantics. This is a hypothesis for the next run, not a validated fix. The backend remains unapproved.


## CI follow-up — código y documentación desincronizados

La revisión posterior al commit de patrones explícitos detectó que la documentación había sido actualizada, pero `experiments/adblock-webkit-spike/src/main.rs` todavía contenía `^*` en `FILTER_LIST` y en la comprobación `required`. La ejecución `53335393139` por tanto no prueba la hipótesis del puerto explícito. Ambos lugares del código se corrigen ahora a `@@||127.0.0.1:*/*allowed.js` y `@@||127.0.0.1:*/*result*`. La siguiente ejecución deberá mostrar el JSON nuevo; no se considera validado el backend hasta observar los cuatro comportamientos esperados.


## CI follow-up — validación previa no alineada

La ejecución `53335393139` falló en `compile_fixture_rules`: las reglas convertidas ya no coincidían con las líneas antiguas `^*` aún presentes en el arreglo `required`. La prueba terminó antes de guardar el JSON o iniciar la comprobación funcional en WebKit. El commit `c02a8b5` actualiza `FILTER_LIST` y `required` al mismo patrón explícito de puerto. La ejecución `53335738774` es la primera que prueba realmente esa versión; todavía no se declara compatibilidad.
