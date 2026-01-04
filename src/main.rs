use adw::prelude::*;
use adw::{Application, ApplicationWindow, HeaderBar};
use gtk::{Box, Button, Label, Orientation};
use gtk4 as gtk;
use libadwaita as adw;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

fn main() {
    let app = Application::builder()
        .application_id("com.example.GtkRustApp")
        .build();

    app.connect_activate(build_ui);

    app.run();
}

fn build_ui(app: &Application) {
    let content = Box::new(Orientation::Vertical, 0);

    let header = HeaderBar::new();

    if is_tiling_wm() {
        header.set_decoration_layout(Some(":close"));
    } else {
        header.set_decoration_layout(Some(":minimize,maximize,close"));
    }

    let clicker_button = Button::builder()
        .label("Start")
        .margin_top(12)
        .margin_bottom(12)
        .margin_start(12)
        .margin_end(12)
        .halign(gtk::Align::Center)
        .width_request(200)
        .height_request(60)
        .build();

    let reset_button = Button::builder()
        .label("Reset")
        .margin_top(12)
        .margin_bottom(12)
        .margin_start(12)
        .margin_end(12)
        .halign(gtk::Align::End)
        .width_request(200)
        .height_request(60)
        .build();

    reset_button.set_visible(false);

    let count = Rc::new(Cell::new(0));
    let count_label = Label::new(None);
    let active_timeout: Rc<RefCell<Option<gtk::glib::SourceId>>> = Rc::new(RefCell::new(None));

    let count_clone = count.clone();
    let count_label_clone = count_label.clone();
    let reset_button_clone = reset_button.clone();
    let clicker_button_clone = clicker_button.clone();
    let active_timeout_clone = active_timeout.clone();
    clicker_button.connect_clicked(move |_| {
        count_clone.set(count_clone.get() + 1);
        count_label_clone.set_text(&format!("{}", count_clone.get()));
        clicker_button_clone.set_label("Click me!");

        if active_timeout_clone.borrow().is_none() {
            let clicker_button_clone = clicker_button_clone.clone();
            let reset_button_clone = reset_button_clone.clone();
            let active_timeout_clone_inner = active_timeout_clone.clone();
            let source_id = gtk::glib::timeout_add_local(Duration::from_millis(1000), move || {
                clicker_button_clone.set_visible(false);
                reset_button_clone.set_visible(true);
                *active_timeout_clone_inner.borrow_mut() = None;
                gtk::glib::ControlFlow::Break
            });
            *active_timeout_clone.borrow_mut() = Some(source_id);
        }
    });

    let count_clone = count.clone();
    let count_label_clone = count_label.clone();
    let clicker_button_clone = clicker_button.clone();
    let reset_button_clone = reset_button.clone();
    let active_timeout_clone = active_timeout.clone();
    reset_button.connect_clicked(move |_| {
        if let Some(source_id) = active_timeout_clone.borrow_mut().take() {
            source_id.remove();
        }
        count_clone.set(0);
        count_label_clone.set_text("0");
        clicker_button_clone.set_label("Start");
        reset_button_clone.set_visible(false);
        clicker_button_clone.set_visible(true);
    });

    content.append(&header);
    content.append(&clicker_button);
    content.append(&count_label);
    content.append(&reset_button);

    let window = ApplicationWindow::builder()
        .application(app)
        .title("GTK Rust CPS Test")
        .default_width(350)
        .default_height(200)
        .content(&content)
        .build();

    window.present();
}

fn is_tiling_wm() -> bool {
    let tiling_wms = [
        "i3",
        "sway",
        "hyprland",
        "bspwm",
        "awesome",
        "dwl",
        "xmonad",
        "qtile",
        "herbstluftwm",
    ];

    if let Ok(desktop) = std::env::var("XDG_CURRENT_DESKTOP") {
        let desktop_lower = desktop.to_lowercase();
        for wm in tiling_wms {
            if desktop_lower.contains(wm) {
                return true;
            }
        }
    }

    // Fallback checks for specific environment variables
    if std::env::var("I3SOCK").is_ok()
        || std::env::var("SWAYSOCK").is_ok()
        || std::env::var("HYPRLAND_INSTANCE_SIGNATURE").is_ok()
    {
        return true;
    }

    false
}
