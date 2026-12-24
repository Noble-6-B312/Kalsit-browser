# Web archive integration research

## What the feature should do

Brave's integrated archive feature is a recovery path for unavailable pages: when a page returns selected HTTP error responses, Brave offers to open an archived copy from the Internet Archive's Wayback Machine. This is not the same as saving a page offline on the user's device.

For Rhovian, the useful scope is deliberately small:

1. Offer an explicit **Open in Wayback Machine** action for the current page.
2. Later, optionally offer **Check for an archived copy** after a confirmed top-level HTTP error.
3. Never silently replace the original page or navigate to an archive without user action.
4. Do not implement local offline-page saving as part of this feature; that is a separate feature with separate storage and compatibility requirements.

Brave's integration was described as offering the latest saved version after HTTP errors, including 404, 410, 451, 500, 502, 503, 504 and several additional server/network gateway codes. Treat that list as historical reference, not as a permanent contract. The supported set should be explicit and testable.

## Wayback API

The Internet Archive documents an Availability JSON API:

- Endpoint: `https://archive.org/wayback/available?url=<URL>`
- If a capture is available, the response includes a closest snapshot URL, timestamp, and status.
- If no capture is available, `archived_snapshots` is empty.

The response's snapshot URL should be validated as HTTPS and as a host under `web.archive.org` before opening it. Do not construct a snapshot URL from untrusted response fields without validation.

The API is useful for a recovery prompt, but it creates an external request. The URL being checked is disclosed to the Internet Archive. Query strings can contain search terms, session identifiers, or other private data; therefore:

- The first implementation should be a user-invoked action that opens the Wayback Machine for the current URL.
- An automatic availability lookup, if added later, must be a separate opt-in setting with a clear explanation of what URL data is sent and when.
- Never send URLs containing embedded credentials.
- Do not send checks for internal/private network addresses, local files, or browser-internal pages.
- Do not log full URLs or API responses in browser telemetry (Rhovian has no browser telemetry).
- Handle timeouts, rate limits, malformed responses, and service outages without affecting normal navigation.

## WebKitGTK integration questions

WebKitGTK exposes the main resource of a WebView and a response object for each WebResource. It also exposes response-policy decisions for network resources, including main documents and subresources. A correct implementation must identify the top-level main document and read its actual HTTP status; it must not mistake a failed image, script, or iframe for a failed page.

The ordinary `load-failed` signal reports load-operation errors such as transport failures. It is not, by itself, proof that an HTTP 404 or 500 response was received: HTTP error responses can still be valid HTTP responses and may render a website's own error page. Do not use `load-failed` alone as the trigger.

Before implementation, verify the exact `webkit6 0.6.1` Rust binding surface for:
- obtaining the main WebResource;
- reading its WebKitURIResponse status code;
- correlating the response to the current top-level navigation;
- avoiding stale response data after redirects or rapid navigation.

If the binding does not expose the required information cleanly, use a small WebKit web-process extension only if justified; do not introduce a proxy or a custom network stack for this feature.

## Proposed behavior

### Stage 1 — explicit archive action

- Add an action to open the current page in Wayback Machine.
- Preserve the exact current URL, excluding the fragment (fragments are client-side and are not sent to the server).
- Do not call the Availability API in the background.
- Keep the original page and browser history intact.

### Stage 2 — optional recovery prompt

Only after Stage 1 and after top-level response handling is proven:

- Detect a documented, configurable set of HTTP error status codes on the main document only.
- Show a small prompt offering to check Wayback.
- Make the external lookup visible and cancellable.
- If a snapshot exists, show its capture date and let the user open it.
- If none exists or the service fails, keep the original error page and show no blocking modal.
- Never trigger on TLS certificate errors, DNS failures, timeouts, blocked requests, subresources, or user cancellation; those are not evidence that the page is archived.

## Test cases

| Case | Expected behavior |
|---|---|
| User invokes archive action on a normal page | Wayback opens for that exact page |
| Main document returns 404 / 410 | Optional prompt appears only when enabled |
| Main document returns 500 / 503 | Optional prompt appears only when enabled |
| A page's image or script returns 404 | No page-level archive prompt |
| Main page redirects then returns 200 | No error prompt |
| TLS certificate error | No archive prompt; certificate warning remains authoritative |
| DNS failure / offline | No automatic archive lookup |
| URL has query parameters | No silent lookup; user sees disclosure before an availability request |
| URL contains credentials or targets localhost/private IP | Lookup is refused |
| Wayback API is unavailable or rate-limited | Normal browsing and original error page remain usable |
| No archived capture exists | Explain no copy was found; do not auto-navigate |

## Current status

Research only. No UI, API request, dependency, or archive lookup has been implemented or tested. This feature is independent of local offline-page saving.
