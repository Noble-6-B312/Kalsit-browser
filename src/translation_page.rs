//! Safe, bounded page-content adapter for the translation pipeline.
 //!
 //! The script is injected into an individual page WebView by the browser
 //! controller. It has no native bridge and exposes only a narrow, document-
 //! local API. A fresh document gets a fresh adapter session.
 
 /// JavaScript adapter installed into a page only when translation is requested.
 pub const PAGE_ADAPTER_SCRIPT: &str = include_str!("../assets/translation/page-adapter.js");
 
 /// Name of the page-local API installed by the adapter.
 pub const PAGE_ADAPTER_GLOBAL: &str = "__kalsitPageTranslationV1";
 