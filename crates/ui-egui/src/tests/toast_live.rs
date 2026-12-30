//! A Constrain Crop shortcut announces the new setting even when the Geometry panel is closed.

use std::time::Duration;

use egui::accesskit::{Live, NodeId, TreeUpdate};
use serde_json::json;

use crate::headless::Headless;
use crate::{LightcraftApp, Services};

const T: Duration = Duration::from_secs(20);

fn tree(h: &Headless) -> &TreeUpdate {
    h.view.accesskit.as_ref().expect("AccessKit is on")
}

fn live(h: &Headless, text: &str) -> Option<NodeId> {
    tree(h).nodes.iter().find(|(_, n)| n.live() == Some(Live::Polite) && n.value() == Some(text)).map(|(id, _)| *id)
}

fn constrained(h: &Headless) -> bool {
    let session = &h.app.session;
    session.develop_of(session.active().unwrap()).unwrap().geometry.constrain_crop
}

#[test]
fn the_constrain_crop_shortcut_announces_its_new_state() {
    let app = LightcraftApp::new(lightcraft_engine::Session::with_demo(), Services { png: None, ..Default::default() });
    let mut h = Headless::new(app, [1200.0, 800.0], 1.0);
    h.view.ctx.enable_accesskit();
    assert!(crate::shortcuts::find_bindable("geometry.constrainCrop").is_some());
    h.app.run("app.setShortcut", json!({"id": "geometry.constrainCrop", "shortcut": "Alt+Shift+K"})).unwrap();
    let r = h.request("ui.set", json!({"view": "detail", "right": "none"}), T);
    assert_eq!(r["ok"], true, "{r}");
    h.settle(T);
    assert!(!constrained(&h));
    let focus = tree(&h).focus;

    let mut previous = None;
    for (enabled, message) in [(true, "Constrain Crop On"), (false, "Constrain Crop Off")] {
        let r = h.request("ui.key", json!({"key": "K", "alt": true, "shift": true}), T);
        assert_eq!(r["ok"], true, "{r}");
        h.step();
        h.step();
        assert_eq!(constrained(&h), enabled);
        let node = live(&h, message).expect("the shortcut announces the new setting");
        assert_ne!(Some(node), previous, "each toast gets its own live node");
        previous = Some(node);
        h.step();
        assert_eq!(live(&h, message), Some(node), "a repaint keeps the same live node");
        assert_eq!(tree(&h).focus, focus, "the toast does not take focus");
    }
    h.app.session.execute("edit.undo", &json!({})).unwrap();
    assert!(constrained(&h), "each press is one undo step");
    h.settle(T);
}

#[test]
fn the_same_toast_shown_again_is_read_out_again() {
    let app = LightcraftApp::new(lightcraft_engine::Session::with_demo(), Services { png: None, ..Default::default() });
    let mut h = Headless::new(app, [1200.0, 800.0], 1.0);
    h.view.ctx.enable_accesskit();
    let r = h.request("ui.set", json!({"view": "detail"}), T);
    assert_eq!(r["ok"], true, "{r}");
    h.settle(T);
    let ctx = h.view.ctx.clone();
    h.app.toast(&ctx, "Nothing to paint");
    h.step();
    h.step();
    let first = live(&h, "Nothing to paint").expect("the toast is a live node");
    h.app.toast(&ctx, "Nothing to paint");
    h.step();
    h.step();
    let again = live(&h, "Nothing to paint").expect("the toast is still read out");
    assert_ne!(again, first, "the same text shown again is a new node, so screen readers announce it again");
}

#[test]
fn hud_toast_close_button_has_high_contrast_in_every_theme() {
    use crate::button::contrast;
    use crate::state::{AppearanceMode, DarkTheme, LightTheme};
    use crate::theme::ThemeKind;

    for kind in ThemeKind::ALL {
        let mut app = LightcraftApp::new(lightcraft_engine::Session::with_demo(), Services { png: None, ..Default::default() });
        match kind {
            ThemeKind::Charcoal => {
                app.ui.settings.appearance_mode = AppearanceMode::Dark;
                app.ui.settings.dark_theme = DarkTheme::Charcoal;
            }
            ThemeKind::Midnight => {
                app.ui.settings.appearance_mode = AppearanceMode::Dark;
                app.ui.settings.dark_theme = DarkTheme::Midnight;
            }
            ThemeKind::Silver => {
                app.ui.settings.appearance_mode = AppearanceMode::Light;
                app.ui.settings.light_theme = LightTheme::Silver;
            }
            ThemeKind::Paper => {
                app.ui.settings.appearance_mode = AppearanceMode::Light;
                app.ui.settings.light_theme = LightTheme::Paper;
            }
        }
        let mut h = Headless::new(app, [1200.0, 800.0], 1.0);
        let r = h.request("ui.set", json!({"view": "detail"}), T);
        assert_eq!(r["ok"], true, "{r}");
        h.settle(T);
        let ctx = h.view.ctx.clone();
        h.app.toast(&ctx, "Masking On");
        h.step();
        h.step();

        let close_rect = h.app.widgets.iter().find(|(id, _)| id == "toast:close").map(|(_, rect)| *rect).expect("toast:close widget registered");
        let img = h.paint();
        let w = img.size[0];
        let h_px = img.size[1];
        let x0 = (close_rect.left().floor().max(0.0) as usize).min(w - 1);
        let y0 = (close_rect.top().floor().max(0.0) as usize).min(h_px - 1);
        let x1 = (close_rect.right().ceil().max(0.0) as usize).min(w);
        let y1 = (close_rect.bottom().ceil().max(0.0) as usize).min(h_px);

        let mut darkest = egui::Color32::WHITE;
        let mut brightest = egui::Color32::BLACK;
        let mut min_luma = f32::INFINITY;
        let mut max_luma = f32::NEG_INFINITY;
        for y in y0..y1 {
            for x in x0..x1 {
                let c = img.pixels[y * w + x];
                let luma = 0.2126 * f32::from(c.r()) + 0.7152 * f32::from(c.g()) + 0.0722 * f32::from(c.b());
                if luma < min_luma {
                    min_luma = luma;
                    darkest = c;
                }
                if luma > max_luma {
                    max_luma = luma;
                    brightest = c;
                }
            }
        }
        let ratio = contrast(brightest, darkest);
        assert!(
            ratio >= 4.5 && max_luma >= 180.0,
            "{kind:?}: HUD toast close × must be clearly legible on dark scrim (got ratio={ratio:.2}, darkest={darkest:?}, brightest={brightest:?})"
        );
    }
}
