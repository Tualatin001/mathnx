#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! MathNX Desktop — native EGUI visual application over the MathNX backend.
//!
//! Usage:
//!   mathnx-desktop [--model ID] [--app ID] [--smoke FRAMES]
//!   mathnx-desktop --list          # list simulation models + MathViz apps
//!   mathnx-desktop --selftest      # headless all-model + MathViz replay audit

mod app;
mod mathviz;
mod render;

use app::DesktopApp;

fn main() -> eframe::Result {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--version" || a == "-V") {
        println!("mathnx-desktop {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    if args.iter().any(|a| a == "--selftest") {
        match selftest() {
            Ok(msg) => {
                println!("{msg}");
                return Ok(());
            }
            Err(err) => {
                eprintln!("selftest failed: {err}");
                std::process::exit(1);
            }
        }
    }
    if args.iter().any(|a| a == "--list") {
        println!("SIMULATION MODELS ({})", mathnx_sim::catalog().len());
        for m in mathnx_sim::catalog() {
            println!(
                "  {:02} {:<24} {} {}",
                m.index + 1,
                m.id,
                m.title_plain,
                m.title_serif
            );
        }
        let viz = mathviz::catalog();
        println!("MATHVIZ VISUALIZATIONS ({})", viz.len());
        for (i, v) in viz.iter().enumerate() {
            println!("  {:02} {:<24} {}", i + 1, v.id, v.title);
        }
        return Ok(());
    }
    let mut initial_model = None;
    let mut initial_app = None;
    let mut max_frames = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--model" if i + 1 < args.len() => {
                let value = args[i + 1].clone();
                if mathviz::index_of(&value).is_some() {
                    initial_app = Some(value);
                } else {
                    initial_model = Some(value);
                }
                i += 2;
            }
            "--app" if i + 1 < args.len() => {
                initial_app = Some(args[i + 1].clone());
                i += 2;
            }
            "--smoke" if i + 1 < args.len() => {
                max_frames = args[i + 1].parse::<u32>().ok().map(|n| n.max(2));
                i += 2;
            }
            "--smoke" => {
                max_frames = Some(10);
                i += 1;
            }
            _ => i += 1,
        }
    }
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 820.0])
            .with_min_inner_size([900.0, 600.0])
            .with_title("MathNX Desktop"),
        ..Default::default()
    };
    eframe::run_native(
        "MathNX Desktop",
        options,
        Box::new(move |cc| {
            Ok(Box::new(DesktopApp::new(
                cc,
                initial_model.clone(),
                initial_app.clone(),
                max_frames,
            )))
        }),
    )
}

fn selftest() -> Result<String, String> {
    use eframe::egui;
    use mathnx_gfx::Painter;
    use mathnx_runtime::World;
    use mathnx_sim::catalog;

    let cat = catalog();
    if cat.len() != 20 {
        return Err(format!("expected 20 catalog models, found {}", cat.len()));
    }
    for id in ["golden_line", "cloth", "truss", "sph_fluid"] {
        if cat.iter().any(|m| m.id == id) {
            return Err(format!("removed model still present: {id}"));
        }
    }
    if !cat.iter().any(|m| m.id == "cloth3d") {
        return Err("cloth3d must remain in catalog".into());
    }
    // Catalog and scene documents are YAML and must round-trip cleanly.
    let catalog_yaml = mathnx_sim::catalog_yaml();
    let parsed_catalog: serde_yaml_ng::Value =
        serde_yaml_ng::from_str(&catalog_yaml).map_err(|e| format!("catalog YAML invalid: {e}"))?;
    if parsed_catalog.as_sequence().map(|s| s.len()) != Some(cat.len()) {
        return Err("catalog YAML does not mirror the 20-model catalog".into());
    }
    let mut yaml_world = World::new("orrery", 960.0, 600.0).map_err(|e| e.to_string())?;
    yaml_world
        .set_param("tilt", 41.0)
        .map_err(|e| e.to_string())?;
    yaml_world.set_paused(true);
    let scene_yaml = yaml_world.scene_yaml();
    if !scene_yaml.contains("model: orrery") || !scene_yaml.contains("tilt: 41") {
        return Err(format!("scene YAML missing expected fields: {scene_yaml}"));
    }
    let mut yaml_target = World::new("three_body", 640.0, 480.0).map_err(|e| e.to_string())?;
    yaml_target
        .load_scene_yaml(&scene_yaml)
        .map_err(|e| format!("scene YAML reloade failed: {e}"))?;
    if yaml_target.model_id() != "orrery" || !yaml_target.is_paused() {
        return Err("scene YAML did not restore model/pause state".into());
    }

    // Verify pointer interaction applies while paused: dragging on Orrery must
    // change its paint list without advancing ticks/sim time.
    let mut orrery = World::new("orrery", 960.0, 600.0).map_err(|e| e.to_string())?;
    orrery.advance(1.0 / 60.0).map_err(|e| e.to_string())?;
    orrery.set_paused(true);
    let before = orrery.stage().data().to_vec();
    orrery.pointer_down(400.0, 300.0);
    orrery.advance(1.0 / 60.0).map_err(|e| e.to_string())?;
    orrery.pointer_move(500.0, 320.0);
    orrery.advance(1.0 / 60.0).map_err(|e| e.to_string())?;
    let after = orrery.stage().data().to_vec();
    if before == after {
        return Err("paused Orrery drag did not change paint list".into());
    }
    if orrery.stats().ticks != 1 {
        return Err("paused drag advanced simulation ticks".into());
    }

    // Replay every model's stage + scope paint list through the native backend
    // in headless egui passes (catches malformed commands / shader panics).
    let ctx = egui::Context::default();
    let mut models = 0usize;
    for m in &cat {
        let mut world = World::new(m.id, 960.0, 600.0).map_err(|e| e.to_string())?;
        for _ in 0..3 {
            world.advance(1.0 / 60.0).map_err(|e| e.to_string())?;
        }
        let telemetry = world.telemetry();
        if telemetry.len() < 4 || telemetry.iter().any(|m| m.value.contains("NaN")) {
            return Err(format!("model {} returned invalid telemetry", m.id));
        }
        let scene = world.scene_yaml();
        if !scene.contains("app: mathnx") || !scene.contains(m.id) {
            return Err(format!("model {} emitted invalid scene YAML", m.id));
        }
        let stage_paint: &Painter = world.stage();
        let scope_paint: &Painter = world.scope_painter();
        let mut stage_r = render::EguiPaintRenderer::new();
        let mut scope_r = render::EguiPaintRenderer::new();
        let raw = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::pos2(0.0, 0.0),
                egui::vec2(1400.0, 900.0),
            )),
            ..Default::default()
        };
        let mut output = ctx.run_ui(raw, |ui| {
            let ctx = ui.ctx().clone();
            egui::CentralPanel::default().show(ui, |ui| {
                let (resp, painter) =
                    ui.allocate_painter(egui::vec2(960.0, 600.0), egui::Sense::hover());
                let s = stage_r.draw(&ctx, &painter, resp.rect, stage_paint);
                if !stage_paint.cmds().is_empty() && s.draws == 0 {
                    panic!("model {} emitted no decoded draw calls", m.id);
                }
                let (resp2, painter2) =
                    ui.allocate_painter(egui::vec2(240.0, 96.0), egui::Sense::hover());
                let _ = scope_r.draw(&ctx, &painter2, resp2.rect, scope_paint);
            });
        });
        let shape_count = output.shapes.len();
        output.textures_delta.clear();
        if shape_count == 0 {
            return Err(format!("model {} rendered no egui shapes", m.id));
        }
        models += 1;
    }
    let (viz_screens, viz_shapes) = mathviz::selftest()?;
    Ok(format!(
        "selftest OK: {models} simulation models + gallery + {viz_screens} MathViz screens replayed through native egui backend ({viz_shapes} MathViz shapes); YAML scenes, paused orbit interaction and MathViz kernel audits verified"
    ))
}
