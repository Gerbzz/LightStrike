//! Non-ignored, Windows-friendly End-to-End smoke tests for LightStrike.
//!
//! Covers:
//! 1. Real-file round-trip: temp library -> real PNG import -> loupe render -> UI Exposure/Contrast
//!    widget edits + tone curve -> Undo/Redo -> persist/close/reopen -> Export & pixel luminance delta.
//! 2. Interactive Develop tools: Masking (Linear, Radial, Brush + local adjustment), Crop &
//!    Straighten, and Remove (spot heal).
//! 3. Settings & Theme persistence: all 4 themes via real Settings UI controls (Spotify neutral
//!    dark + PWDS Strike Orange verification), SDK Reduce Motion checkbox, interactive AI Agents
//!    tab, and `ui.json` round-trip.
//! 4. Responsive multi-view & resolved controls at 1440x900 and 1024x700: Photo Grid, Square Grid,
//!    Detail, Compare, Survey, People, Map, real Back/Forward history, right-rail `More` menu,
//!    top-right Settings gear (`icon:preferences`), and disabled update menu hygiene.

use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::time::Duration;

use egui::Color32;
use lightcraft_engine::Session;
use lightcraft_engine::export::{ExportOptions, export_photo};
use serde_json::{Value, json};

use crate::headless::Headless;
use crate::state::{Dialog, UiState, ViewMode};
use crate::theme::{ThemeKind, Tokens};
use crate::{LightcraftApp, Services};

const REQ: Duration = Duration::from_secs(20);
const SETTLE: Duration = Duration::from_secs(30);

fn ask(h: &mut Headless, method: &str, params: Value) -> Value {
    let r = h.request(method, params.clone(), REQ);
    assert_eq!(r["ok"], true, "{method} {params}: {r}");
    assert!(h.settle(SETTLE), "{method}: UI did not settle");
    r["result"].clone()
}

fn exec(h: &mut Headless, command: &str, params: Value) -> Value {
    ask(h, "engine.execute", json!({"command": command, "params": params}))
}

fn enabled(h: &Headless, id: &str) -> bool {
    crate::control::widget_hit(&h.app, id).unwrap_or_else(|| panic!("missing {id}")).enabled
}

fn click(h: &mut Headless, id: &str) {
    assert!(enabled(h, id), "{id} should be enabled");
    ask(h, "ui.clickWidget", json!({"id": id}));
}

fn fresh_temp_dir(label: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("lightstrike-e2e-{label}-{}-{}", std::process::id(), lightcraft_preview::next_tick()));
    std::fs::create_dir_all(&dir).expect("create temp smoke directory");
    dir
}

fn write_png_fixture(path: &Path) {
    let image = lightcraft_raster::Rgba8::from_fn(64, 48, |x, y| [(28 + x) as u8, (22 + y) as u8, (26 + (x + y) / 3) as u8, 255]);
    let bytes = lightcraft_codecs::encode_png(&lightcraft_codecs::EncodeImage::rgba8(&image), &lightcraft_codecs::EncodeMeta::default())
        .expect("encode png fixture");
    std::fs::write(path, bytes).expect("write png fixture");
}

fn mean_luminance(png_bytes: &[u8]) -> f64 {
    let decoded = lightcraft_codecs::decode(png_bytes, Default::default()).expect("decode exported png");
    assert!(!decoded.image.data.is_empty());
    let sum: f64 = decoded.image.data.iter().map(|[r, g, b]| 0.2126 * f64::from(*r) + 0.7152 * f64::from(*g) + 0.0722 * f64::from(*b)).sum();
    sum / (decoded.image.data.len() as f64)
}

#[test]
fn real_file_import_develop_undo_persist_reopen_export_round_trip() {
    let root = fresh_temp_dir("roundtrip");
    let incoming = root.join("incoming");
    let library = root.join("library");
    let out = root.join("export");
    std::fs::create_dir_all(&incoming).unwrap();
    std::fs::create_dir_all(&out).unwrap();
    let photo_file = incoming.join("sample.png");
    write_png_fixture(&photo_file);

    let out_for_write = out.clone();
    let make_services = move || {
        let out_dir = out_for_write.clone();
        Services {
            local_places: Some(Vec::new()),
            write: Some(Box::new(move |path, bytes| {
                let p = Path::new(path);
                assert!(p.starts_with(&out_dir), "export escaped temp out dir: {p:?}");
                let mut file = std::fs::OpenOptions::new().write(true).create(true).truncate(true).open(p).map_err(|e| e.to_string())?;
                file.write_all(bytes).map_err(|e| e.to_string())?;
                file.sync_all().map_err(|e| e.to_string())
            })),
            ..Default::default()
        }
    };

    let mut session = Session::new().with_fs();
    let opened = session.open_library(&library, false).expect("create temp disk library");
    assert!(opened.created);
    let mut h = Headless::new(LightcraftApp::new(session, make_services()), [1440.0, 900.0], 1.0);
    assert!(h.settle(SETTLE));

    // Import real PNG into disk-backed library
    let imported = exec(&mut h, "library.import", json!({"paths": [photo_file.to_string_lossy()], "mode": "copy"}));
    let imported_ids = imported["imported"].as_array().expect("imported array");
    assert_eq!(imported_ids.len(), 1, "{imported}");
    let id = h.app.session.catalog.photos().find(|p| p.file_name == "sample.png").expect("imported sample.png").id;

    // Select & open Detail View
    exec(&mut h, "library.select", json!({"ids": [id.0]}));
    ask(&mut h, "ui.set", json!({"view": "detail", "right": "edit", "openSections": ["light"]}));
    let inspect = ask(&mut h, "ui.inspect", json!({}));
    assert!(inspect["loupe"]["failed"].is_null(), "{inspect}");
    assert_eq!(inspect["loupe"]["source"], json!("render"), "{inspect}");

    let export_opts_json = json!({"format": "png", "longEdge": 32, "bitDepth": 8, "colorSpace": "srgb", "metadata": "none"});
    let export_opts = ExportOptions::from_params(&export_opts_json).unwrap();
    let baseline = export_photo(&mut h.app.session, id, &export_opts, 1).unwrap();
    let base_luma = mean_luminance(&baseline.bytes);

    // Edit Exposure & Contrast via real UI slider value inputs + parametric tone curve
    ask(&mut h, "ui.clickWidget", json!({"id": "sliderValue:light.exposure"}));
    ask(&mut h, "ui.text", json!({"text": "1.50"}));
    ask(&mut h, "ui.key", json!({"key": "Enter"}));
    assert!((h.app.session.catalog.photo(id).unwrap().develop.light.exposure - 1.5).abs() < 1e-6);

    ask(&mut h, "ui.clickWidget", json!({"id": "sliderValue:light.contrast"}));
    ask(&mut h, "ui.text", json!({"text": "25"}));
    ask(&mut h, "ui.key", json!({"key": "Enter"}));
    assert!((h.app.session.catalog.photo(id).unwrap().develop.light.contrast - 25.0).abs() < 1e-6);

    exec(&mut h, "develop.set", json!({"control": "curve.highlights", "value": 20}));

    // Verify Undo & Redo round-trip
    exec(&mut h, "edit.undo", json!({}));
    exec(&mut h, "edit.undo", json!({}));
    assert!((h.app.session.catalog.photo(id).unwrap().develop.light.contrast - 0.0).abs() < 1e-6);
    exec(&mut h, "edit.redo", json!({}));
    exec(&mut h, "edit.redo", json!({}));
    assert!((h.app.session.catalog.photo(id).unwrap().develop.light.contrast - 25.0).abs() < 1e-6);

    // Persist, close, drop, and reopen library from disk
    h.app.session.persist().expect("persist catalog");
    h.app.session.close_library().expect("close library");
    drop(h);

    let mut reopened = Session::new().with_fs();
    assert!(!reopened.open_library(&library, false).expect("reopen library").created);
    let mut h = Headless::new(LightcraftApp::new(reopened, make_services()), [1440.0, 900.0], 1.0);
    assert!(h.settle(SETTLE));

    let restored = h.app.session.catalog.photo(id).expect("persisted photo").as_ref().clone();
    assert!((restored.develop.light.exposure - 1.5).abs() < 1e-6);
    assert!((restored.develop.light.contrast - 25.0).abs() < 1e-6);
    assert!((restored.develop.curve.highlights - 20.0).abs() < 1e-6);

    // Export through app command and verify real decoded pixel luminance delta
    exec(&mut h, "library.select", json!({"ids": [id.0]}));
    let mut export_params = export_opts_json.clone();
    export_params["dir"] = json!(out.to_string_lossy());
    let exported = exec(&mut h, "app.export", export_params);
    let exported_path = PathBuf::from(exported["files"][0]["path"].as_str().expect("exported path"));
    let exported_bytes = std::fs::read(&exported_path).expect("read exported png");
    let edited_luma = mean_luminance(&exported_bytes);
    assert!(edited_luma > base_luma * 1.15, "exported photo must reflect exposure+curve brighten: base={base_luma:.4}, edited={edited_luma:.4}");

    h.app.session.close_library().unwrap();
    drop(h);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn interactive_develop_tools_masking_crop_remove_smoke() {
    let mut h = Headless::new(LightcraftApp::new(Session::with_demo(), Services::default()), [1440.0, 900.0], 1.0);
    assert!(h.settle(SETTLE));
    let id = h.app.session.visible_cloned()[0];
    exec(&mut h, "library.select", json!({"ids": [id.0]}));
    ask(&mut h, "ui.set", json!({"view": "detail", "leftPanel": false}));

    // 1. Masking: Linear, Radial, Brush + local adjustment
    exec(&mut h, "panel.masking", json!({}));
    exec(&mut h, "mask.add", json!({"kind": "linear", "start": [0.5, 0.0], "end": [0.5, 0.45], "name": "Sky"}));
    exec(&mut h, "mask.adjust", json!({"values": {"exposure": -0.5, "temp": 15}}));
    exec(&mut h, "mask.add", json!({"kind": "radial", "center": [0.5, 0.5], "rx": 0.2, "ry": 0.2, "feather": 60, "name": "Glow"}));
    exec(&mut h, "mask.adjust", json!({"values": {"exposure": 0.4}}));
    exec(&mut h, "mask.add", json!({"kind": "brush", "name": "Local Brush"}));
    assert_eq!(h.app.session.catalog.photo(id).unwrap().develop.masks.len(), 3);

    // 2. Crop & Straighten
    exec(&mut h, "panel.crop", json!({}));
    exec(&mut h, "crop.set", json!({"rect": [0.08, 0.08, 0.92, 0.92], "angle": 2.5}));
    let geom = &h.app.session.catalog.photo(id).unwrap().develop.crop.geometry;
    assert!((geom.rect.x0 - 0.08).abs() < 1e-3 && (geom.rect.x1 - 0.92).abs() < 1e-3, "{geom:?}");
    assert!((geom.angle - 2.5).abs() < 1e-3, "{geom:?}");

    // 3. Remove (Spot Heal)
    exec(&mut h, "panel.remove", json!({}));
    exec(&mut h, "spot.add", json!({"mode": "heal", "points": [[0.35, 0.45]], "size": 0.04, "source": [0.1, 0.1]}));
    assert_eq!(h.app.session.catalog.photo(id).unwrap().develop.spots.len(), 1);
}

#[test]
fn settings_themes_spotify_dark_and_ui_json_persistence_smoke() {
    let mut h = Headless::new(LightcraftApp::new(Session::with_demo(), Services::default()), [1440.0, 900.0], 1.0);
    assert!(h.settle(SETTLE));

    // Open Settings -> Interface and cycle all 4 themes via real SDK Appearance + radio cards
    exec(&mut h, "app.settings", json!({}));
    assert!(matches!(h.app.ui.dialog, Some(Dialog::Settings { .. })));
    ask(&mut h, "ui.clickWidget", json!({"id": "button:settingsTab-interface"}));

    for (mode_btn, radio_id, expected_kind) in [
        ("button:settingsAppearance-1", "radio:theme-midnight", ThemeKind::Midnight),
        ("button:settingsAppearance-2", "radio:theme-silver", ThemeKind::Silver),
        ("button:settingsAppearance-2", "radio:theme-paper", ThemeKind::Paper),
        ("button:settingsAppearance-1", "radio:theme-charcoal", ThemeKind::Charcoal),
    ] {
        ask(&mut h, "ui.clickWidget", json!({"id": mode_btn}));
        ask(&mut h, "ui.clickWidget", json!({"id": radio_id}));
        assert_eq!(crate::theme::current(&h.view.ctx), Some(expected_kind), "{radio_id}");
        let tokens = Tokens::for_kind(expected_kind);
        if expected_kind.is_dark() {
            assert_eq!(tokens.accent, Color32::from_rgb(0xF9, 0x73, 0x16));
            assert_eq!(tokens.on_accent, Color32::BLACK);
            assert_eq!(tokens.chrome.r(), tokens.chrome.g());
            assert_eq!(tokens.chrome.g(), tokens.chrome.b());
        }
    }

    // Verify SDK Reduce Motion checkbox on Interface tab
    assert!(h.app.widgets.iter().any(|(id, _)| id == "check:settings.reduceMotion"), "Reduce motion must be registered via SDK Checkbox");
    let before_rm = h.app.ui.settings.reduce_motion;
    ask(&mut h, "ui.clickWidget", json!({"id": "check:settings.reduceMotion"}));
    assert_ne!(h.app.ui.settings.reduce_motion, before_rm);

    // Verify AI Agents tab exposes interactive standalone controls (never a dead-end static hint)
    ask(&mut h, "ui.clickWidget", json!({"id": "button:settingsTab-agents"}));
    for id in ["button:settingsAgentsCopyLaunch", "button:settingsAgentsCopyMcp", "button:settingsAgentsDocs"] {
        assert!(h.app.widgets.iter().any(|(w, _)| w == id), "AI Agents tab missing interactive control {id}");
    }

    // Verify ui.json serialization persistence round-trip
    let json_text = serde_json::to_string(&h.app.ui).expect("serialize UiState");
    let restored: UiState = serde_json::from_str(&json_text).expect("deserialize UiState");
    assert_eq!(restored.settings.theme(None), ThemeKind::Charcoal);
    assert_eq!(restored.settings.reduce_motion, h.app.ui.settings.reduce_motion);
}

#[test]
fn responsive_multiview_and_resolved_controls_smoke() {
    for [w, height] in [[1440.0_f32, 900.0], [1024.0, 700.0]] {
        let mut h = Headless::new(LightcraftApp::new(Session::with_demo(), Services::default()), [w, height], 1.0);
        assert!(h.settle(SETTLE));

        // 1. Cycle every primary workspace view cleanly at both desktop and narrow sizes
        for (cmd, expected) in [
            ("view.photoGrid", ViewMode::PhotoGrid),
            ("view.squareGrid", ViewMode::SquareGrid),
            ("view.detail", ViewMode::Detail),
            ("view.compare", ViewMode::Compare),
            ("view.survey", ViewMode::Survey),
            ("view.people", ViewMode::People),
            ("view.map", ViewMode::Map),
        ] {
            exec(&mut h, cmd, json!({}));
            assert_eq!(h.app.ui.view, expected, "{w}x{height} {cmd}");
        }

        // 2. Real Back -> Forward history wiring (topbar `icon:back` and `icon:forward`),
        //    plus clearing stale forward history when navigating directly to a new view.
        exec(&mut h, "view.photoGrid", json!({}));
        exec(&mut h, "view.detail", json!({}));
        assert_eq!(h.app.ui.view, ViewMode::Detail);
        click(&mut h, "icon:back");
        assert_eq!(h.app.ui.view, ViewMode::PhotoGrid, "view.back returned to PhotoGrid");
        assert!(!enabled(&h, "icon:back"), "the grid has no further back step");
        assert!(!h.app.ui.nav_forward.is_empty(), "forward history populated after view.back");
        click(&mut h, "icon:forward");
        assert_eq!(h.app.ui.view, ViewMode::Detail, "clicking icon:forward returned to Detail");
        assert!(!enabled(&h, "icon:forward"));
        exec(&mut h, "view.back", json!({}));
        assert!(!h.app.ui.nav_forward.is_empty());
        exec(&mut h, "view.map", json!({}));
        assert!(h.app.ui.nav_forward.is_empty(), "direct view navigation clears stale forward history");
        exec(&mut h, "view.detail", json!({}));

        // 3. Right rail `More` (`icon:more`) opens overflow menu rather than Dialog::About
        assert!(h.app.ui.dialog.is_none());
        click(&mut h, "icon:more");
        assert!(h.app.ui.dialog.is_none(), "right-rail icon:more must open overflow menu, never Dialog::About");
        assert!(enabled(&h, "menu:more-dialog.copySettings"));
        assert!(!enabled(&h, "menu:more-dialog.pasteSettings"));
        // Dismiss the More overflow popup before clicking top-bar controls
        ask(&mut h, "ui.key", json!({"key": "Escape"}));
        assert!(crate::control::widget_hit(&h.app, "menu:more-dialog.copySettings").is_none());

        // 4. Top-right Settings gear (`icon:preferences`) opens Settings dialog
        ask(&mut h, "ui.clickWidget", json!({"id": "icon:preferences"}));
        assert!(matches!(h.app.ui.dialog, Some(Dialog::Settings { .. })));
        h.app.ui.dialog = None;
        assert!(h.settle(SETTLE));

        // 5. Disabled updater must NOT appear in menu bar entries
        assert!(h.app.updates_disabled());
        let menu_ids: Vec<String> = crate::menus::menu_entries(&h.app).into_iter().map(|e| e.id).collect();
        assert!(!menu_ids.iter().any(|id| id == "app.checkForUpdates"), "app.checkForUpdates must be hidden when updates are disabled");
    }
}

#[test]
fn photo_and_more_menus_share_edit_commands_and_their_live_state() {
    let mut h = Headless::new(LightcraftApp::new(Session::with_demo(), Services::default()), [1440.0, 900.0], 1.0);
    assert!(h.settle(SETTLE));
    let id = h.app.session.active().unwrap();
    exec(&mut h, "develop.set", json!({"control": "light.exposure", "value": 1.25}));
    click(&mut h, "menu:Photo");
    assert!(!enabled(&h, "menuitem:develop.paste"));
    click(&mut h, "menuitem:develop.copy");
    assert!(h.app.session.clipboard.is_some());

    let more = |h: &mut Headless, command: &str| {
        click(h, "icon:more");
        let row = format!("menu:more-{command}");
        click(h, &row);
        assert!(crate::control::widget_hit(&h.app, &row).is_none(), "{command} left its popup open");
    };
    let exposure = |h: &Headless| h.app.session.catalog.photo(id).unwrap().develop.light.exposure;
    more(&mut h, "develop.reset");
    assert_eq!(exposure(&h), 0.0);
    more(&mut h, "develop.paste");
    assert_eq!(exposure(&h), 1.25);
    exec(&mut h, "edit.undo", json!({}));
    assert_eq!(exposure(&h), 0.0);
    exec(&mut h, "edit.undo", json!({}));
    assert_eq!(exposure(&h), 1.25);

    for command in ["view.soloSections", "view.histogram", "view.showOriginal"] {
        let was = crate::menubar::checked(&h.app, command).unwrap();
        more(&mut h, command);
        assert_eq!(crate::menubar::checked(&h.app, command), Some(!was));
        more(&mut h, command);
        assert_eq!(crate::menubar::checked(&h.app, command), Some(was));
    }
    more(&mut h, "dialog.pasteSettings");
    assert!(matches!(h.app.ui.dialog, Some(Dialog::PasteSettings { .. })));
}

#[test]
fn empty_library_disables_unavailable_actions_in_both_toolbar_layouts() {
    for width in [1600.0, 900.0] {
        let mut app = LightcraftApp::new(Session::new(), Services::default());
        app.ui.view = ViewMode::PhotoGrid;
        app.ui.left_panel = true;
        let mut h = Headless::new(app, [width, 800.0], 1.0);
        assert!(h.settle(SETTLE));
        for id in ["icon:back", "icon:forward", "icon:share"] {
            assert!(!enabled(&h, id), "{id} at {width}");
        }
        if width == 1600.0 {
            for id in ["icon:compare", "flag:pick", "flag:reject", "star:bottom:3", "button:copySettings"] {
                assert!(!enabled(&h, id), "{id}");
            }
        } else {
            click(&mut h, "icon:viewOptions");
            assert!(!enabled(&h, "menu:view-compare"));
            click(&mut h, "menu:view-squareGrid");
            assert_eq!(h.app.ui.view, ViewMode::SquareGrid);
        }
        click(&mut h, "icon:more");
        for cmd in [
            "develop.copy",
            "dialog.copySettings",
            "develop.paste",
            "dialog.pasteSettings",
            "develop.reset",
            "photo.convertNegative",
            "dialog.cull",
            "view.showOriginal",
        ] {
            assert!(!enabled(&h, &format!("menu:more-{cmd}")), "{cmd} at {width}");
        }
        click(&mut h, "menu:more-app.shortcuts");
        assert!(matches!(h.app.ui.dialog, Some(Dialog::Shortcuts)));
    }
}
