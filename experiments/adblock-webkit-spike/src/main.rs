use std::{
    io::{BufRead, BufReader, Write},
    net::{SocketAddr, TcpListener},
    sync::{Arc, Mutex},
    thread,
    time::{Duration, Instant},
};

use adblock::lists::{FilterSet, ParseOptions};
use gtk::prelude::*;
use webkit6::prelude::*;

const FILTER_ID: &str = "kalsit-local-fixture-v1";

// All requests are directed to a loopback HTTP server. No external list or host is used.
const FILTER_LIST: &str = r#"
||127.0.0.1^
@@||127.0.0.1:*/*allowed.js
@@||127.0.0.1:*/*result*
127.0.0.1##.ad-slot
"#;

const PAGE: &str = r#"<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <title>Kalsit content-filter fixture</title>
  <script src="/blocked.js"></script>
  <script src="/allowed.js"></script>
</head>
<body>
  <h1>WebKit content-filter fixture</h1>
  <p id="status">The main document must load.</p>
  <div class="ad-slot">This element should be hidden by the cosmetic rule.</div>
  <script>
    window.addEventListener("load", () => {
      const element = document.querySelector(".ad-slot");
      const display = getComputedStyle(element).display;
      fetch("/result?display=" + encodeURIComponent(display));
    });
  </script>
</body>
</html>"#;

fn start_fixture_server() -> (SocketAddr, Arc<Mutex<Vec<String>>>) {
    let listener = TcpListener::bind(("127.0.0.1", 0))
        .expect("could not bind the local fixture server");
    let address = listener.local_addr().expect("missing local address");
    let requests = Arc::new(Mutex::new(Vec::<String>::new()));
    let requests_for_thread = Arc::clone(&requests);

    thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            let Ok(reader_stream) = stream.try_clone() else {
                continue;
            };
            let mut reader = BufReader::new(reader_stream);
            let mut request_line = String::new();
            if reader.read_line(&mut request_line).is_err() {
                continue;
            }
            let path = request_line
                .split_whitespace()
                .nth(1)
                .unwrap_or("/")
                .to_string();
            requests_for_thread
                .lock()
                .expect("request log poisoned")
                .push(path.clone());

            let (status, content_type, body) = match path.split('?').next().unwrap_or("/") {
                "/index.html" => ("200 OK", "text/html; charset=utf-8", PAGE),
                "/allowed.js" => (
                    "200 OK",
                    "application/javascript",
                    "window.allowedFixtureScriptLoaded = true;",
                ),
                "/blocked.js" => (
                    "200 OK",
                    "application/javascript",
                    "window.blockedFixtureScriptLoaded = true;",
                ),
                "/result" => ("204 No Content", "text/plain", ""),
                _ => ("404 Not Found", "text/plain", "not found"),
            };

            let response = format!(
                "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            let _ = stream.write_all(response.as_bytes());
            let _ = stream.flush();
        }
    });

    (address, requests)
}

fn compile_fixture_rules() -> Result<(Vec<u8>, usize), String> {
    let mut filter_set = FilterSet::new(true);
    filter_set.add_filter_list(FILTER_LIST.to_string(), ParseOptions::default());

    let (rules, converted_lines) = filter_set
        .into_content_blocking()
        .map_err(|_| "adblock-rust conversion requires debug information".to_string())?;

    let required = [
        "||127.0.0.1^",
        "@@||127.0.0.1:*/*allowed.js",
        "@@||127.0.0.1:*/*result*",
        "127.0.0.1##.ad-slot",
    ];
    let missing: Vec<&str> = required
        .into_iter()
        .filter(|expected| !converted_lines.iter().any(|line| line == expected))
        .collect();

    if !missing.is_empty() {
        return Err(format!(
            "adblock-rust did not convert required fixture rules: {}",
            missing.join(", ")
        ));
    }

    let rule_count = rules.len();
    let json = serde_json::to_vec_pretty(&rules)
        .map_err(|error| format!("could not serialize converted rules: {error}"))?;

    // Keep converter output visible in CI while the compatibility fixture is under diagnosis.
    println!("CONVERTED RULE COUNT: {rule_count}");
    println!("CONVERTED SOURCE LINES: {converted_lines:#?}");
    println!("WEBKIT CONTENT-BLOCKING JSON:\n{}", String::from_utf8_lossy(&json));

    Ok((json, rule_count))
}

fn main() {
    let (address, requests) = start_fixture_server();
    let page_uri = format!("http://127.0.0.1:{}/index.html", address.port());

    let app = gtk::Application::builder()
        .application_id("dev.kalsit.AdblockWebKitSpike")
        .build();

    app.connect_activate(move |app| {
        let manager = webkit6::UserContentManager::new();
        let view = webkit6::WebView::builder()
            .user_content_manager(&manager)
            .build();
        view.set_hexpand(true);
        view.set_vexpand(true);

        let status = gtk::Label::new(Some("Preparing the local filter fixture…"));
        status.set_xalign(0.0);
        status.set_margin_start(12);
        status.set_margin_end(12);
        status.set_margin_top(8);
        status.set_margin_bottom(8);

        let root = gtk::Box::new(gtk::Orientation::Vertical, 0);
        root.append(&status);
        root.append(&view);

        let window = gtk::ApplicationWindow::builder()
            .application(app)
            .title("Kalsit — adblock / WebKit isolated spike")
            .default_width(1000)
            .default_height(720)
            .child(&root)
            .build();
        window.present();

        let (json, rule_count) = match compile_fixture_rules() {
            Ok(result) => result,
            Err(error) => {
                eprintln!("CONVERSION FAILED: {error}");
                std::process::exit(1);
            }
        };

        status.set_text(&format!(
            "Converted {rule_count} rules. Compiling and loading them in WebKit…"
        ));

        let store_path = std::env::temp_dir().join("kalsit-adblock-webkit-spike");
        if let Err(error) = std::fs::create_dir_all(&store_path) {
            eprintln!("Could not create filter store: {error}");
            std::process::exit(1);
        }
        let store = webkit6::UserContentFilterStore::new(
            store_path.to_string_lossy().as_ref(),
        );
        let bytes = gtk::glib::Bytes::from_owned(json);
        let manager_for_task = manager.clone();
        let view_for_task = view.clone();
        let status_for_task = status.clone();
        let requests_for_task = Arc::clone(&requests);
        let page_uri_for_task = page_uri.clone();
        let app_for_task = app.clone();

        gtk::glib::MainContext::default().spawn_local(async move {
            let filter_result = async {
                store.save_future(FILTER_ID, &bytes).await?;
                store.load_future(FILTER_ID).await
            }
            .await;

            let filter = match filter_result {
                Ok(filter) => filter,
                Err(error) => {
                    eprintln!("WEBKIT FILTER STORE FAILED: {error}");
                    std::process::exit(1);
                }
            };

            manager_for_task.add_filter(&filter);
            status_for_task.set_text(
                "Filter loaded. Testing document, blocked resource, exception and CSS selector…",
            );
            view_for_task.load_uri(&page_uri_for_task);

            let deadline = Instant::now() + Duration::from_secs(15);
            let app_for_timer = app_for_task.clone();
            gtk::glib::timeout_add_local(Duration::from_millis(250), move || {
                let seen = requests_for_task
                    .lock()
                    .expect("request log poisoned")
                    .clone();

                let document_loaded = seen.iter().any(|path| path == "/index.html");
                let exception_allowed = seen.iter().any(|path| path == "/allowed.js");
                let cosmetic_applied = seen
                    .iter()
                    .any(|path| path == "/result?display=none");
                let blocked_resource_stayed_blocked =
                    !seen.iter().any(|path| path.starts_with("/blocked.js"));

                if document_loaded
                    && exception_allowed
                    && cosmetic_applied
                    && blocked_resource_stayed_blocked
                {
                    status_for_task.set_text(
                        "PASS — main document loaded; blocked.js was not requested; allowed.js loaded; .ad-slot is hidden.",
                    );
                    println!("PASS — observed local requests: {seen:?}");
                    app_for_timer.quit();
                    return gtk::glib::ControlFlow::Break;
                }

                if Instant::now() >= deadline {
                    status_for_task.set_text(&format!(
                        "INCOMPLETE — observed requests: {seen:?}. Expected /index.html, /allowed.js and /result?display=none; /blocked.js must be absent."
                    ));
                    eprintln!("INCOMPLETE — observed local requests: {seen:?}");
                    std::process::exit(1);
                }

                gtk::glib::ControlFlow::Continue
            });
        });
    });

    app.run();
}
