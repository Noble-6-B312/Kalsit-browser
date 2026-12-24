# Prototype test matrix

This matrix defines what must be checked before the initial WebKitGTK candidate is accepted. A test is not passed merely because the application compiles.

| Area | Test | Expected result |
|---|---|---|
| Isolated widget spike | Open the standalone GTK/Libadwaita tab prototype with native placeholder pages | TabView and TabBar initialize inside the existing GTK application shell |
| TabBar binding | Create the TabBar and bind it to the TabView | Tabs reflect page creation, selection, and closure without a custom duplicate tab list |
| Close-page contract | Request a tab close through the tab widget | Application handler explicitly calls close_page_finish and stops default propagation |
| Last-tab policy | Close the only page in the isolated spike | Application creates a fresh native start page and leaves a valid selected page |
| Page title handling | Set a page title containing markup-like characters | Tab displays it as plain text; no markup or HTML interpretation occurs |
| Selected-page notification | Switch between native placeholder pages | Selected page identity and title update exactly once per selection change |
| Tab container dependency | Install/run on Debian 13 with the selected GTK theme | Tab widgets load using the packaged system libadwaita; no missing runtime library |
| Tab creation | Open a new tab from the toolbar and keyboard shortcut | A new native start page appears and becomes selected |
| Tab switching | Open two pages, switch repeatedly | Each tab restores its own URI, title, loading and back/forward state |
| Background page events | Load a page in tab A, switch to B, then let A redirect/finish | A's events do not overwrite B's address bar, status, title, or navigation controls |
| Tab close | Close a background tab, then close the selected tab | Correct remaining tab is selected; no stale callbacks update the window |
| Last tab | Close the only remaining tab | Documented policy is followed (new start tab or application close); never leave invalid selected-page state |
| Close with active work | Attempt to close a tab with a download or permission request | Work is not silently discarded; explicit close policy is applied |
| Tab reorder | Reorder tabs and switch between them | Page identity and state remain attached to the same tab |
| WebKit new-window request | Open a link requesting a new browsing context | Request is handled intentionally or safely rejected; no orphaned WebView |
| Renderer termination | Terminate a test web process for one tab | Browser window remains responsive; affected tab shows recoverable error state |
| KDE appearance | Inspect tab bar under the user's KDE GTK theme on Wayland | No forced GNOME header bar/layout; tab controls remain legible and usable |
| Accessibility and keyboard | Navigate tab controls using keyboard and assistive technology | Focus order, accessible labels, and switching shortcuts work |
| Multi-tab memory | Compare 1, 3, 5 and 10 simple tabs plus media tabs | Record total app/process memory and workload; no automatic suspension is enabled before measurements |
| Startup | Launch on Debian 13 / KDE / Wayland | Window opens without crash |
| Start page | Launch the application without interacting | Native start page appears without a network request |
| Start page navigation | Enter a URL or search in the toolbar from the start page | The same address entry navigates to the WebKit view |
| Home | Navigate to a page, then press Home | Native start page returns and the address entry is cleared |
| Home during load | Start a slow page and press Home | Loading is stopped and the start page remains visible |
| Navigation controls at startup | Launch the application before navigating | Back, Forward, Reload, and Stop are disabled |
| Navigation controls on Home | Navigate to a page, press Home, then inspect the toolbar | Back, Forward, and Reload are disabled while the native start page is visible |
| Navigation controls on web page | Navigate to a page and then visit another page | Back becomes enabled only when WebKit has a previous entry; Forward becomes enabled only when a forward entry exists; Reload is enabled while a web page is shown |
| Navigation | Load HTTP and HTTPS pages | Page loads; certificate errors remain visible |
| Address resolution | Enter a dotted domain without a scheme | HTTPS destination is selected |
| Address resolution | Enter localhost with a port or an IP address | A web destination is selected |
| Search | Enter a single ordinary word | DuckDuckGo search URL is generated |
| Search | Enter a phrase containing spaces and punctuation | Query is encoded as one search parameter without changing its meaning |
| Search safety | Enter ftp:, javascript:, or an unsupported about: page | Input is rejected; it is not converted into a search |
| Address safety | Enter embedded credentials | Navigation is rejected and the address field indicates an error |
| Redirects | Follow ordinary redirects | Final destination loads |
| Load state | Start a page load, receive content, and finish | Status label moves through loading/receiving/ready states |
| Load failure | Request an unreachable test host | Failure URI and error are shown; browser window remains usable |
| Stop loading | Start a deliberately slow page, then press Stop | WebKit cancels the load, the status reads “Carga detenida”, and the window remains usable |
| Stop control state | Observe Stop before, during, and after navigation | Stop is disabled when idle and enabled only while a load is active |
| Redirect UI | Load a controlled redirect | Address bar follows the committed/final URI |
| History label | Inspect the toolbar and history popover | User-facing labels are Spanish: “Historial”, “Borrar historial”, and “No hay páginas recientes” |
| History pages | Visit several pages and open Historial | Committed page addresses appear newest-first and can be reopened |
| History deduplication | Revisit an address already in Historial | Address moves to the front without a duplicate entry |
| History limit | Visit more than 30 distinct addresses | Only the newest 30 remain in the session list |
| History lifetime | Close and reopen the application | The list starts empty; no browsing history is persisted yet |
| Clear history | Add several pages, then use Borrar historial | The list becomes empty immediately and no addresses remain visible in the popover |
| JavaScript | Exercise a modern JS-heavy site | Core interactions work |
| Authentication | Sign in to a test account on a supported site | Login and session flow complete |
| Media | Play HTML5 audio and video | Playback and controls work |
| Downloads | Download a normal file | User can save it to a chosen location |
| Uploads | Upload a test file | File chooser and upload work |
| Web APIs | Test WebAssembly and WebGL examples | Required APIs work or limitations are documented |
| Permissions | Request camera/microphone on a test page | Permission is not silently granted |
| Stability | Browse several sites for an extended session | No repeatable crash or runaway resource use |
| Recovery | Trigger a renderer/page failure where possible | Browser remains recoverable |
| Privacy | Inspect browser-owned network activity | No undocumented browser telemetry or tracking |

## Content-blocking test matrix (planned; not implemented)

| Area | Test | Expected result |
|---|---|---|
| Conversion | Convert a small known ABP list with adblock-rust | JSON is valid; converted rule count and successful source-line count are recorded |
| Conversion coverage | Include unsupported scriptlet, redirect, CSP, and removeparam rules | Unsupported behavior is documented; it is not reported as active |
| Rule-count ceiling | Generate a rule set near and above the conservative WebKit ceiling observed in Brave's integration | Oversized sets are rejected without silent truncation; the previous working filter remains active |
| Coverage reporting | Measure network and cosmetic conversion fixtures independently | Counts and unsupported behavior are reported separately; no combined misleading coverage percentage |
| WebKit bridge | Import converted JSON into WebKit's filter store | Filter compiles and can be attached to a WebView |
| Rule ordering | Combine block, exception, first-party document, and cosmetic rules in a single fixture | Converter order is preserved; allow rules and `ignore-previous-rules` behave as intended |
| Resource vocabulary | Exercise each resource type emitted by the converter on the Debian 13 WebKitGTK runtime | Every emitted type is accepted and matches the intended resource; unknown types are not silently assumed supported |
| Cosmetic scope | Apply a cosmetic rule on the main page and a nested frame | Only the intended document/frame is modified |
| Site bypass | Append a domain-scoped `ignore-previous-rules` rule for one fixture origin | Protection is bypassed only for that origin and does not disable other sites; if this cannot be proven, per-site bypass design is revised |
| Atomic replacement | Compile a valid replacement while an old filter is active, then simulate compilation failure | Old filter remains active unless replacement compilation succeeds |
| Manager filter removal | Add and remove a filter from a manager while a controlled page issues requests | Record behavior for in-flight requests, subsequent requests, and next navigation; no timing is assumed |
| Multiple manager filters | Attach two deliberately conflicting test filters | Establish whether composition/order is defined; production continues to use one combined filter until proven |
| Existing WebView update | Replace the filter on a manager already used by a live WebView | Determine whether current documents and future requests change; if ambiguous, require controlled reload/recreation |
| Shared filter object | Reuse one loaded filter across two managers and WebViews | Both views behave consistently without sharing mutable browser state |
| Versioned identifiers | Save a candidate using a fresh generation identifier while the active generation remains stored | Candidate compilation does not overwrite the active generation |
| Candidate verification | Save and then load a candidate filter before activation | Candidate is activated only after load succeeds |
| Crash recovery | Simulate restart with old manifest, new orphan candidate, and missing active generation | Startup selects only the manifest generation or known-good fallback; orphan is ignored |
| Manifest durability | Interrupt active-generation manifest replacement at each write stage | Startup reads either a complete old or complete new manifest; filesystem guarantees are documented |
| Garbage collection | Keep active and previous known-good generations while removing older orphans | No active or recovery filter is removed |
| Web-process extension | Load a minimal extension and receive a test request | Extension initializes in the web process and observes the request; do not use the current generated callback until its nullability defect is fixed |
| Nullable callback safety | Trigger an ordinary request with no redirect response (only after a null-safe adapter exists) | Handler safely handles a null response pointer without constructing a Rust reference |
| Redirect callback safety | Trigger a real HTTP redirect (only after a null-safe adapter exists) | Handler safely receives the non-null previous response and matches the redirected URL |
| Request cancellation | Cancel one controlled third-party request in `send-request` (only after callback safety and context mapping are proven) | Only the matching request is cancelled; top-level page remains usable |
| Request exceptions | Apply an exception rule to the same controlled request | Request is allowed when the exception should win |
| Redirect context | Follow a controlled redirect chain | Redirect matching uses the new URL and previous response context correctly |
| Request context | Test top-level, nested iframe, script, image, stylesheet, fetch/XHR, websocket, and media requests | Resource type, initiating frame URL, and party context are classified correctly; ambiguous context is allowed rather than guessed |
| Network rules | Block a known third-party test resource | Resource is blocked without blocking the top-level page |
| Exceptions | Add a matching allow/exception rule | Exception wins according to the filter semantics |
| Cosmetic rules | Hide a known test element | Only the intended element is hidden |
| First-party documents | Navigate between local test pages | Top-level navigation is never blocked by an ordinary subresource rule |
| Site control | Disable protection for one test origin | That site's requests/content are no longer filtered |
| Global control | Turn protection off | No content filter remains active |
| Compatibility | Test GitHub, Reddit, YouTube, Discord Web, Google Docs, and authentication flows | Core functions remain usable with protection enabled |
| False positives | Exercise sign-in, media, uploads, downloads, payments, and embedded widgets | No critical first-party resource is blocked |
| Updates | Replace a list with a newer version | New filter compiles before replacing the previous working filter |
| Failure recovery | Feed malformed or unsupported list content | Existing working filters remain active; error is visible |

Protection must have a per-site disable path and a global off switch before being enabled by default. Begin with conservative lists; do not assume the full Brave/uBlock rule set can be represented by WebKit's content-filter format. The detailed integration spike is in [docs/adblocking.md](adblocking.md).

## Web archive test matrix (planned; not implemented)

| Area | Test | Expected result |
|---|---|---|
| Explicit action | Open current page in Wayback from the browser menu | Opens the matching archive page only after user action |
| Main-document status | Main page returns 404 or 410 | Recovery prompt appears only when the optional feature is enabled |
| Server failure | Main page returns 500 or 503 | Recovery prompt appears only when enabled |
| Subresource | Image, script, or iframe returns 404 | No page-level archive prompt |
| Redirect | Page redirects and final response is 200 | No error prompt |
| TLS / network | Certificate, DNS, offline, timeout, or cancellation error | No automatic archive lookup |
| Privacy | URL contains query parameters or credentials | No silent lookup; credential-bearing URLs are refused |
| API failure | Wayback is unavailable, rate-limited, or returns malformed JSON | Original page/error remains usable |
| No capture | Availability API reports no archived snapshot | No automatic navigation |

The detailed behavior and privacy policy are in [docs/web-archive.md](web-archive.md).

## Test record

For every test run, record:

- Date and Debian package versions.
- Rust compiler and crate versions.
- WebKitGTK runtime version.
- Desktop session (Wayland or X11).
- Hardware and graphics driver.
- Test URL and exact steps.
- Result, logs, and known limitations.

## Status

All runtime checks are **not yet tested**. GitHub Actions must not be used while the user's monthly Actions quota is exhausted. Local compilation and desktop testing will be done when available on the Debian 13 machine.
