use webkit6::{gtk, prelude::*};
use webkit6::gtk::prelude::*;

const APP_ID: &str = "dev.rhovian.Browser";
const START_PAGE: &str = "https://example.com";

fn main() -> gtk::glib::ExitCode {
    let app = gtk::Application::builder()
        .application_id(APP_ID)
        .build();

    app.connect_activate(|app| {
        let window = gtk::ApplicationWindow::builder()
            .application(app)
            .title("Rhovian")
            .default_width(1100)
            .default_height(760)
            .build();

        let web_view = webkit6::WebView::new();
        web_view.load_uri(START_PAGE);

        window.set_child(Some(&web_view));
        window.present();
    });

    app.run();
}
