# Search engine architecture

Status: built-in provider selection and persistence are implemented for DuckDuckGo, Google, and Bing. Custom-provider editing is not implemented.

## Decision

DuckDuckGo may remain the initial default, but it must not be a permanent browser assumption. Users must be able to change the default search engine without rebuilding Caldris or editing source code.

The address bar remains the single entry point for both URLs and search terms. URL classification and search-provider selection are separate responsibilities:
- URL input is parsed and validated as navigation.
- Search input is encoded by a selected search-provider definition.
- External HTTP/HTTPS requests bypass search-provider selection entirely.

## Current implementation

`BrowserSettings` in `src/settings.rs` reads and writes a GLib KeyFile at the user's XDG configuration directory under `rhovian-browser/settings.ini`. It stores the active provider's identifier, display name, and template. Missing configuration uses the built-in DuckDuckGo default; malformed or invalid provider data is rejected, and the application reports the load error while continuing with safe defaults. The address bar now receives the loaded provider value. The toolbar's compact search menu offers DuckDuckGo, Google, and Bing. Selecting an option validates and saves it before the address bar uses it; if saving fails, the previous provider remains active. The selected provider name is shown on the menu button.

`SearchProvider` contains an identifier, display name, and URL template. Its URL builder requires one `%s` placeholder as a query-parameter value, validates HTTPS, host, and absence of embedded credentials, then encodes submitted text through URL query-pair handling. `resolve_input_with_provider` classifies addresses independently and delegates only search terms to the supplied provider. The compatibility `resolve_input` wrapper still selects DuckDuckGo for existing callers. The running application instead loads a validated provider from `BrowserSettings` and passes it to `resolve_input_with_provider`. The toolbar selection UI uses the built-in catalogue; custom-provider editing remains out of scope for this first iteration. Templates placing the placeholder in a path or fragment are intentionally unsupported.

## Reference behavior

Firefox is a useful behavior reference, not a source-code template. Its Search settings allow users to select a default provider, manage available providers, add custom providers, and control suggestions independently. Custom providers can be described by a URL template containing a query placeholder. See Mozilla's current help pages:
- Manage search settings: https://support.mozilla.org/en-US/kb/change-your-default-search-settings-firefox
- Add custom search engines: https://support.mozilla.org/en-US/kb/add-custom-search-engine-firefox

For Caldris, adopt the user-control principle without copying Firefox's UI, internal data format, or extension ecosystem.

## Provider model

A provider definition should contain only the data required to build a search request:
- Stable internal identifier.
- User-visible display name.
- HTTPS search URL template with one explicit query placeholder.
- Optional keyword shortcut, if keyword search is implemented.
- Built-in/user-added origin and enabled state.

The active provider is stored in the GLib KeyFile as an identifier, display name, and validated template. Provider definitions and preferences should continue to have one owner and one validation path.

## Custom provider validation

- Require HTTPS for provider templates by default.
- Require exactly one supported query placeholder.
- Parse the template as a URL and encode the query as a URL query parameter; never concatenate raw search text into a URL.
- Reject credentials, malformed templates, unsupported schemes, and ambiguous placeholders.
- Do not fetch remote provider definitions automatically.
- Do not silently replace a provider or change the user's default.
- Avoid sending keystrokes or suggestions to a provider before the user submits a search. Suggestions, if added later, must be separately opt-in and clearly disclosed.

## Privacy and network boundaries

Changing a search provider changes which external service receives submitted search terms. Caldris should make that consequence clear in settings. Search requests are user-initiated network requests; there must be no browser-owned telemetry or background search requests.

The provider choice must not affect:
- External links opened by Discord, games, or other applications.
- HTTP/HTTPS links received through desktop URI handling.
- WebKit popup policy.
- Site navigation or redirect handling.

## Initial provider and future choices

DuckDuckGo can be the initial default. The architecture must support adding other providers such as Google, Bing, Brave Search, or a user-defined HTTPS template, subject to their current endpoint behavior and terms. Listing a provider does not imply endorsement or a partnership.

Keep the built-in catalogue small and maintained. Custom-provider support should be added as a separate feature with its own validation and persistence tests.

## Remaining implementation sequence

1. Test provider switching, persistence across restarts, unknown provider IDs, corrupted configuration, and write failures.
2. Verify that external URI navigation never passes through search resolution.
3. Consider custom-provider management only after the built-in selector is stable and its validation path is covered.

The built-in selector and persistent preference are implemented in source; runtime behavior still requires local verification.
