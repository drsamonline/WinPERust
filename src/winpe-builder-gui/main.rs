//! WinPERust Desktop Builder GUI.
//!
//! Look: Windows Phone / Metro colorful square-tile multipage UI with
//! 7-page Guided Wizard, per-tool RAM vs USB placement selector, live
//! `boot.wim` & RAM calculator, hideable Live Output pane, and zero
//! background console window.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use eframe::egui::{self, Color32, RichText, Stroke};
use winpe_core::config::{CatalogRoot, CatalogSet};
use winpe_core::plan::{self, ToolSelection, WinPePlan};
use winpe_core::wizard::{self, WizardChoices};

const SURFACE: Color32 = Color32::from_rgb(0xFF, 0xFF, 0xFF);
const BORDER: Color32 = Color32::from_rgb(0xAC, 0xAC, 0xAC);
const TEXT: Color32 = Color32::from_rgb(0x00, 0x00, 0x00);
const TEXT_DIM: Color32 = Color32::from_rgb(0x5A, 0x5A, 0x5A);
const BUTTON_FACE: Color32 = Color32::from_rgb(0xE1, 0xE1, 0xE1);

const SECTION_BLUE: Color32 = Color32::from_rgb(0x00, 0x67, 0xC0);
const SECTION_BLUE_BG: Color32 = Color32::from_rgb(0xE8, 0xF2, 0xFC);
const SECTION_TEAL: Color32 = Color32::from_rgb(0x00, 0x73, 0x67);
const SECTION_TEAL_BG: Color32 = Color32::from_rgb(0xE4, 0xF5, 0xF2);
const SECTION_AMBER: Color32 = Color32::from_rgb(0xB4, 0x43, 0x00);
const SECTION_GREEN: Color32 = Color32::from_rgb(0x10, 0x7C, 0x10);
const SECTION_GREEN_BG: Color32 = Color32::from_rgb(0xE8, 0xF5, 0xE8);
const SECTION_PURPLE: Color32 = Color32::from_rgb(0x5C, 0x2D, 0x91);
const SECTION_PURPLE_BG: Color32 = Color32::from_rgb(0xF2, 0xEC, 0xF9);

const STATUS_OK: Color32 = Color32::from_rgb(0x10, 0x7C, 0x10);
const STATUS_WARN: Color32 = Color32::from_rgb(0x8A, 0x50, 0x00);
const STATUS_ERR: Color32 = Color32::from_rgb(0xC5, 0x0F, 0x1F);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Stage {
    Source,
    Wizard,
    Build,
    Tools,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum StatusKind {
    Ready,
    Ok,
    Err,
}

struct WinPeBuilderApp {
    stage: Stage,
    wizard_step: usize,
    build_step: usize,
    tools_step: usize,
    catalog: Result<CatalogSet, String>,
    profile: String,
    target_os: String,
    source_kind: String,
    source_path: String,
    english_only: bool,
    strip_wow64: bool,
    prune_fonts: bool,
    prune_services: bool,
    keep_wlan_wan: bool,
    inject_crt_x64: bool,
    scratch_space_mb: u32,
    harvest_host_drivers: bool,
    export_host_wifi_profiles: bool,
    media_target: String,
    verify_qemu: bool,
    hybridkit_plan: String,
    tool_placements: BTreeMap<String, String>,
    tool_filter: String,
    plan_path: String,
    out_dir: String,
    lines: Vec<String>,
    show_output: bool,
    status: String,
    status_kind: StatusKind,
}

impl Default for WinPeBuilderApp {
    fn default() -> Self {
        let catalog = CatalogRoot::discover()
            .ok_or_else(|| "cannot locate catalog/profiles.json".to_string())
            .and_then(|r| r.load().map_err(|e| e.to_string()));
        let mut app = Self {
            stage: Stage::Source,
            wizard_step: 0,
            build_step: 0,
            tools_step: 0,
            catalog,
            profile: "pe10-rescue".into(),
            target_os: "win10".into(),
            source_kind: "winre".into(),
            source_path: r"C:\Windows\System32\Recovery\Winre.wim".into(),
            english_only: true,
            strip_wow64: true,
            prune_fonts: true,
            prune_services: true,
            keep_wlan_wan: true,
            inject_crt_x64: true,
            scratch_space_mb: 256,
            harvest_host_drivers: false,
            export_host_wifi_profiles: false,
            media_target: "iso".into(),
            verify_qemu: false,
            hybridkit_plan: String::new(),
            tool_placements: BTreeMap::new(),
            tool_filter: String::new(),
            plan_path: "winpe-plan.json".into(),
            out_dir: String::new(),
            lines: vec![
                "Choose a Win10/11 ADK winpe.wim, ISO, or WinRE source to begin.".into(),
            ],
            show_output: true,
            status: "Ready".into(),
            status_kind: StatusKind::Ready,
        };
        app.apply_profile_defaults("pe10-rescue");
        app
    }
}

impl WinPeBuilderApp {
    fn set_ok(&mut self, status: impl Into<String>, lines: Vec<String>) {
        self.status = status.into();
        self.status_kind = StatusKind::Ok;
        self.lines = lines;
    }

    fn fail(&mut self, status: impl Into<String>, msg: String) {
        self.status = status.into();
        self.status_kind = StatusKind::Err;
        self.lines = vec![msg];
    }

    fn apply_profile_defaults(&mut self, profile_id: &str) {
        let Ok(cat) = &self.catalog else {
            return;
        };
        let Some(prof) = cat.find_profile(profile_id) else {
            return;
        };
        self.profile = prof.id.clone();
        self.target_os = prof.target_os.clone();
        self.english_only = prof.english_only;
        self.strip_wow64 = prof.strip_wow64;
        self.prune_fonts = prof.prune_fonts;
        self.prune_services = prof.prune_services;
        self.keep_wlan_wan = prof.keep_wlan_wan;
        self.inject_crt_x64 = prof.inject_crt_x64;
        self.scratch_space_mb = prof.scratch_space_mb;
        self.media_target = if prof.id == "pe-universal-usb" {
            "usb".into()
        } else {
            "iso".into()
        };
        self.tool_placements.clear();
        for id in &prof.default_tools {
            if let Some(meta) = cat.find_tool(id) {
                let place = if self.media_target == "iso" && meta.placement == "usb" {
                    "ram".to_string()
                } else {
                    meta.placement.clone()
                };
                self.tool_placements.insert(meta.id.clone(), place);
            }
        }
    }

    fn build_plan(&self) -> Result<(WinPePlan, &CatalogSet), String> {
        let cat = self
            .catalog
            .as_ref()
            .map_err(|e| format!("Catalog error: {e}"))?;
        let tools: Vec<ToolSelection> = self
            .tool_placements
            .iter()
            .map(|(id, place)| ToolSelection {
                id: id.clone(),
                placement: place.clone(),
            })
            .collect();
        let choices = WizardChoices {
            profile: self.profile.clone(),
            target_os: Some(self.target_os.clone()),
            source_kind: self.source_kind.clone(),
            source_path: self.source_path.clone(),
            media_target: self.media_target.clone(),
            english_only: Some(self.english_only),
            strip_wow64: Some(self.strip_wow64),
            prune_fonts: Some(self.prune_fonts),
            prune_services: Some(self.prune_services),
            keep_wlan_wan: Some(self.keep_wlan_wan),
            inject_crt_x64: Some(self.inject_crt_x64),
            scratch_space_mb: Some(self.scratch_space_mb),
            harvest_host_drivers: self.harvest_host_drivers,
            export_host_wifi_profiles: self.export_host_wifi_profiles,
            verify_qemu: self.verify_qemu,
            hybridkit_plan: if self.hybridkit_plan.trim().is_empty() {
                None
            } else {
                Some(self.hybridkit_plan.trim().to_string())
            },
            tools: Some(tools),
        };
        let plan = wizard::build_plan(&choices, cat)?;
        plan::validate(&plan, cat).map_err(|e| e.to_string())?;
        Ok((plan, cat))
    }

    fn resolved_out_dir(&self) -> PathBuf {
        if self.out_dir.trim().is_empty() {
            let p = self.plan_path.trim();
            let stem = p.strip_suffix(".json").unwrap_or(p);
            PathBuf::from(format!("{stem}.winpe"))
        } else {
            PathBuf::from(self.out_dir.trim())
        }
    }

    fn preview_plan(&mut self) {
        match self.build_plan() {
            Ok((plan, cat)) => {
                let mut lines = vec!["WinPE Plan Preview:".into()];
                lines.extend(plan::summary_lines(&plan, cat));
                self.set_ok("Preview updated", lines);
            }
            Err(e) => self.fail("Plan preview failed", e),
        }
    }

    fn save_plan(&mut self) -> bool {
        match self.build_plan() {
            Ok((plan, cat)) => {
                let target = self.plan_path.trim().to_string();
                if let Err(e) = plan::write_plan(&plan, &target) {
                    self.fail("Save plan failed", e.to_string());
                    return false;
                }
                let mut lines = vec![format!("Saved WinPE plan: {target}")];
                lines.extend(plan::summary_lines(&plan, cat));
                self.set_ok(format!("Saved {target}"), lines);
                true
            }
            Err(e) => {
                self.fail("Plan validation failed", e);
                false
            }
        }
    }

    fn stage_build(&mut self) -> bool {
        let (plan, cat) = match self.build_plan() {
            Ok(pair) => pair,
            Err(e) => {
                self.fail("Build validation failed", e);
                return false;
            }
        };
        let out = self.resolved_out_dir();
        match winpe_core::build::run(&plan, cat, &out, None) {
            Ok(rep) => {
                let mut lines = vec![format!("Staged micro WinPE scripts into {}", rep.out_dir.display())];
                lines.extend(rep.manifest.files.iter().map(|f| format!("  {f}")));
                self.set_ok("Staged WinPE build", lines);
                true
            }
            Err(e) => {
                self.fail("Staging failed", e.to_string());
                false
            }
        }
    }

    fn verify_build(&mut self) {
        let out = self.resolved_out_dir();
        match winpe_core::build::verify_build_dir(&out) {
            Ok(lines) => self.set_ok("Verified staged build", lines),
            Err(e) => self.fail("Verify failed", e.to_string()),
        }
    }

    fn run_doctor(&mut self) {
        let diags = winpe_core::doctor::run(self.catalog.as_ref().ok());
        self.set_ok(
            "Host diagnostics complete",
            diags.iter().map(|d| d.line()).collect(),
        );
    }

    fn run_self_tests(&mut self) {
        let Ok(cat) = &self.catalog else {
            self.fail("Checks failed", "Catalog not loaded".into());
            return;
        };
        let checks = winpe_core::selftest::run(cat);
        let failed = checks.iter().filter(|c| !c.ok).count();
        let lines: Vec<String> = checks.iter().map(|c| c.line()).collect();
        if failed == 0 {
            self.set_ok("All catalog checks passed", lines);
        } else {
            self.fail("Self-check failed", lines.join("\n"));
        }
    }

    fn browse_source(&mut self) {
        if let Some(p) = rfd::FileDialog::new()
            .set_title("Choose ADK winpe.wim, Winre.wim, or Windows ISO")
            .add_filter("Windows images", &["wim", "esd", "iso"])
            .pick_file()
        {
            self.source_path = p.display().to_string();
        }
    }

    fn inspect_source(&mut self) {
        let p = self.source_path.trim().to_string();
        if p.is_empty() {
            self.fail("Missing source", "Select a .wim or .iso file first.".into());
            return;
        }
        if Path::new(&p)
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("wim") || e.eq_ignore_ascii_case("esd"))
        {
            match winpe_dism::read_image(&p) {
                Ok(info) => {
                    let mut lines = vec![format!(
                        "{} ({}): {} image(s)",
                        info.path, info.kind, info.image_count
                    )];
                    for idx in info.indexes {
                        lines.push(format!(
                            "  [{}] {} (arch={}, ver={}, langs={})",
                            idx.index,
                            idx.name,
                            idx.arch.as_deref().unwrap_or("-"),
                            idx.version.as_deref().unwrap_or("-"),
                            idx.languages.join(",")
                        ));
                    }
                    self.set_ok(format!("Inspected {p}"), lines);
                }
                Err(e) => self.fail("Inspect failed", e.to_string()),
            }
        } else {
            self.set_ok(
                format!("Selected ISO {p}"),
                vec![format!("Source path set to {p}; proceed to Guided Wizard.")],
            );
        }
    }
}

fn tile_box(
    ui: &mut egui::Ui,
    title: &str,
    sub: &str,
    accent: Color32,
    add: impl FnOnce(&mut egui::Ui),
) {
    egui::Frame::none()
        .fill(SURFACE)
        .stroke(Stroke::new(1.5_f32, accent))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            egui::Frame::none()
                .fill(accent)
                .inner_margin(egui::Margin::symmetric(10.0, 6.0))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(title.to_ascii_uppercase())
                                .strong()
                                .size(13.0)
                                .color(SURFACE),
                        );
                        if !sub.is_empty() {
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    ui.label(
                                        RichText::new(sub)
                                            .color(Color32::from_rgb(0xEB, 0xF2, 0xFA))
                                            .small(),
                                    );
                                },
                            );
                        }
                    });
                });
            egui::Frame::none()
                .fill(SURFACE)
                .inner_margin(egui::Margin::symmetric(10.0, 8.0))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
                    add(ui);
                });
        });
    ui.add_space(8.0);
}

fn nav_tile(
    ui: &mut egui::Ui,
    title: &str,
    sub: &str,
    accent: Color32,
    tint: Color32,
    active: bool,
) -> egui::Response {
    let w = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(w, 50.0), egui::Sense::click());
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    if ui.is_rect_visible(rect) {
        let p = ui.painter();
        let bg = if active {
            accent
        } else if resp.hovered() {
            tint
        } else {
            SURFACE
        };
        p.rect_filled(rect, 0.0, bg);
        p.rect_stroke(
            rect,
            0.0,
            Stroke::new(1.5_f32, if active || resp.hovered() { accent } else { BORDER }),
        );
        if !active {
            p.rect_filled(
                egui::Rect::from_min_max(rect.min, egui::pos2(rect.max.x, rect.min.y + 4.0)),
                0.0,
                accent,
            );
        }
        p.text(
            egui::pos2(rect.min.x + 10.0, rect.min.y + 11.0),
            egui::Align2::LEFT_TOP,
            title,
            egui::FontId::proportional(13.5),
            if active { SURFACE } else { TEXT },
        );
        p.text(
            egui::pos2(rect.min.x + 10.0, rect.min.y + 29.0),
            egui::Align2::LEFT_TOP,
            sub,
            egui::FontId::proportional(11.5),
            if active {
                Color32::from_rgb(0xEB, 0xF2, 0xFA)
            } else {
                TEXT_DIM
            },
        );
    }
    resp
}

fn step_bar(ui: &mut egui::Ui, steps: &[&str], current: &mut usize, accent: Color32, tint: Color32) {
    ui.columns(steps.len(), |cols| {
        for (idx, lbl) in steps.iter().enumerate() {
            let active = *current == idx;
            let done = idx < *current;
            let fill = if active {
                accent
            } else if done {
                tint
            } else {
                SURFACE
            };
            let text_col = if active { SURFACE } else { TEXT };
            let btn = egui::Button::new(RichText::new(*lbl).strong().small().color(text_col))
                .fill(fill)
                .stroke(Stroke::new(1.0_f32, if active || done { accent } else { BORDER }))
                .min_size(egui::vec2(cols[idx].available_width(), 26.0));
            if cols[idx].add(btn).clicked() {
                *current = idx;
            }
        }
    });
    ui.add_space(8.0);
}

fn seg_btn(ui: &mut egui::Ui, label: &str, selected: bool, accent: Color32) -> egui::Response {
    ui.add(
        egui::Button::new(
            RichText::new(label)
                .strong()
                .small()
                .color(if selected { SURFACE } else { TEXT }),
        )
        .fill(if selected { accent } else { BUTTON_FACE })
        .stroke(Stroke::new(1.0_f32, if selected { accent } else { BORDER })),
    )
}

impl eframe::App for WinPeBuilderApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("menu").show(ctx, |ui| {
            egui::menu::bar(ui, |ui| {
                ui.menu_button("File", |ui| {
                    if ui.button("Save Plan JSON").clicked() {
                        ui.close_menu();
                        self.save_plan();
                    }
                    if ui.button("Exit").clicked() {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                });
                ui.menu_button("View", |ui| {
                    ui.checkbox(&mut self.show_output, "Show Live Output Panel");
                });
                ui.menu_button("Help", |ui| {
                    ui.label(
                        RichText::new(format!(
                            "{} {}",
                            winpe_core::tool_name(),
                            winpe_core::tool_version()
                        ))
                        .strong(),
                    );
                    ui.label("Micro Win10/11 PE + Rust Universal Recovery Builder");
                    ui.separator();
                    ui.label(format!("Author: {}", winpe_core::tool_author()));
                    ui.hyperlink_to(winpe_core::tool_website_display(), winpe_core::tool_website());
                });
            });
        });

        egui::TopBottomPanel::bottom("status").show(ctx, |ui| {
            ui.horizontal(|ui| {
                let (tag, col) = match self.status_kind {
                    StatusKind::Ready => ("[READY]", TEXT_DIM),
                    StatusKind::Ok => ("[OK]", STATUS_OK),
                    StatusKind::Err => ("[ERR]", STATUS_ERR),
                };
                ui.label(RichText::new(tag).color(col).strong().small());
                ui.label(RichText::new(&self.status).color(TEXT_DIM));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let lbl = if self.show_output { "Hide Log" } else { "Show Log" };
                    if ui
                        .small_button(format!("{lbl} ({})", self.lines.len()))
                        .clicked()
                    {
                        self.show_output = !self.show_output;
                    }
                });
            });
        });

        if self.show_output {
            egui::SidePanel::right("output")
                .default_width(340.0)
                .min_width(240.0)
                .show(ctx, |ui| {
                    tile_box(ui, "LIVE OUTPUT", &format!("{} line(s)", self.lines.len()), SECTION_GREEN, |ui| {
                        ui.horizontal(|ui| {
                            if ui.small_button("Copy All").clicked() {
                                ctx.copy_text(self.lines.join("\n"));
                            }
                            if ui.small_button("Clear").clicked() {
                                self.lines.clear();
                            }
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.small_button("Hide").clicked() {
                                    self.show_output = false;
                                }
                            });
                        });
                        ui.add_space(4.0);
                        let mut text = self.lines.join("\n");
                        egui::ScrollArea::vertical().show(ui, |ui| {
                            ui.add(
                                egui::TextEdit::multiline(&mut text)
                                    .font(egui::TextStyle::Monospace)
                                    .desired_width(f32::INFINITY),
                            );
                        });
                    });
                });
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            // App Banner + Live Footprint Summary
            egui::Frame::none()
                .fill(SURFACE)
                .stroke(Stroke::new(1.0_f32, BORDER))
                .inner_margin(egui::Margin::symmetric(10.0, 6.0))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("WINPERUST").size(16.0).strong().color(SECTION_BLUE));
                        ui.label(
                            RichText::new(format!("by {} |", winpe_core::tool_author()))
                                .color(TEXT_DIM)
                                .small(),
                        );
                        ui.hyperlink_to(
                            RichText::new(winpe_core::tool_website_display()).small(),
                            winpe_core::tool_website(),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if let Ok((plan, cat)) = self.build_plan() {
                                let m = plan::analyze(&plan, cat);
                                ui.label(
                                    RichText::new(format!(
                                        "Est. WIM ~{} MB | USB ~{} MB | Min RAM {} MB",
                                        m.estimated_wim_mb, m.estimated_usb_mb, m.recommended_ram_mb
                                    ))
                                    .strong()
                                    .color(STATUS_OK)
                                    .small(),
                                );
                            }
                        });
                    });
                });
            ui.add_space(8.0);

            ui.columns(4, |cols| {
                let tiles = [
                    (Stage::Source, "1. SOURCE", "Win10/11 ADK or ISO", SECTION_BLUE, SECTION_BLUE_BG),
                    (Stage::Wizard, "2. WIZARD", "7-Step Easy Builder", SECTION_TEAL, SECTION_TEAL_BG),
                    (Stage::Build, "3. BUILD & USB", "Stage, ISO & Flash", SECTION_GREEN, SECTION_GREEN_BG),
                    (Stage::Tools, "4. TOOLS", "Doctor & Catalogs", SECTION_PURPLE, SECTION_PURPLE_BG),
                ];
                for (i, (st, t, s, acc, bg)) in tiles.into_iter().enumerate() {
                    if nav_tile(&mut cols[i], t, s, acc, bg, self.stage == st).clicked() {
                        self.stage = st;
                    }
                }
            });
            ui.add_space(8.0);

            egui::ScrollArea::vertical().show(ui, |ui| match self.stage {
                Stage::Source => self.ui_source(ui),
                Stage::Wizard => self.ui_wizard(ui),
                Stage::Build => self.ui_build(ui),
                Stage::Tools => self.ui_tools(ui),
            });
        });
    }
}

impl WinPeBuilderApp {
    fn ui_source(&mut self, ui: &mut egui::Ui) {
        tile_box(ui, "Source Win10 / Win11 PE Base", "ADK winpe.wim, Winre.wim, or Windows ISO", SECTION_BLUE, |ui| {
            ui.horizontal(|ui| {
                ui.label("Kind:");
                for k in wizard::SOURCE_KINDS {
                    if seg_btn(ui, &k.to_ascii_uppercase(), self.source_kind == k, SECTION_BLUE).clicked() {
                        self.source_kind = k.to_string();
                    }
                }
            });
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                let w = (ui.available_width() - 210.0).max(160.0);
                ui.add(egui::TextEdit::singleline(&mut self.source_path).desired_width(w));
                if ui.button("Browse...").clicked() {
                    self.browse_source();
                }
                if ui.button("Inspect").clicked() {
                    self.inspect_source();
                }
            });
            ui.add_space(8.0);
            if seg_btn(ui, "Next: Guided Wizard >", true, SECTION_TEAL).clicked() {
                self.stage = Stage::Wizard;
                self.wizard_step = 0;
            }
        });
    }

    fn ui_wizard(&mut self, ui: &mut egui::Ui) {
        const STEPS: [&str; 7] = [
            "1. OS Base",
            "2. Profile",
            "3. Strip Rules",
            "4. Drivers",
            "5. Tools Picker",
            "6. Media Target",
            "7. Review & Save",
        ];
        step_bar(ui, &STEPS, &mut self.wizard_step, SECTION_TEAL, SECTION_TEAL_BG);

        match self.wizard_step {
            0 => tile_box(ui, "Win10 or Win11 x64 Base (No Win7 PE)", "Target OS", SECTION_BLUE, |ui| {
                ui.horizontal(|ui| {
                    for os in wizard::TARGET_OS {
                        if seg_btn(ui, &os.to_ascii_uppercase(), self.target_os == os, SECTION_BLUE).clicked() {
                            self.target_os = os.to_string();
                        }
                    }
                });
                ui.add_space(8.0);
                ui.label(RichText::new("Optional HybridKit Windows Plan Handoff (Deploy + Tweaks together):").small());
                ui.add(egui::TextEdit::singleline(&mut self.hybridkit_plan).hint_text("optional path to HybridKit plan.json").desired_width(ui.available_width()));
            }),
            1 => tile_box(ui, "Choose Micro Size or Full Hiren's-Class Suite", "Profiles", SECTION_TEAL, |ui| {
                let list = self.catalog.as_ref().map(|c| c.profiles.clone()).unwrap_or_default();
                for p in &list {
                    let selected = self.profile == p.id;
                    if seg_btn(
                        ui,
                        &format!("{}  [~{} MB WIM | {} MB RAM] — {}", p.id, p.estimated_wim_mb, p.min_ram_mb, p.name),
                        selected,
                        SECTION_TEAL,
                    )
                    .clicked()
                    {
                        self.apply_profile_defaults(&p.id);
                    }
                    ui.label(RichText::new(&p.description).color(TEXT_DIM).small());
                    ui.add_space(4.0);
                }
            }),
            2 => tile_box(ui, "English-Only & Surgical Micro-Strip Rules", "Maximize space saved", SECTION_AMBER, |ui| {
                ui.checkbox(&mut self.english_only, "English-Only (en-US): strip all non-English .mui + \\boot\\ / \\efi\\ locale folders (~20–45 MB)");
                ui.checkbox(&mut self.strip_wow64, "Pure-x64 Strip WOW64 (SysWOW64 + WinSxS wow64_* ~45 MB)");
                ui.checkbox(&mut self.prune_fonts, "Prune oversized CJK .ttc fonts (keeps segoeui + consola ~60–105 MB)");
                ui.checkbox(&mut self.prune_services, "Prune non-recovery PE services (keeps ~14–18 core services)");
                ui.checkbox(&mut self.inject_crt_x64, "Inject x64 VCRUNTIME140 / MSVCP140 DLLs (~2 MB for C++ OSS tools)");
                ui.horizontal(|ui| {
                    ui.label("FBWF RAM Scratch Space (MB):");
                    for mb in [64u32, 128, 256, 512] {
                        if seg_btn(ui, &mb.to_string(), self.scratch_space_mb == mb, SECTION_AMBER).clicked() {
                            self.scratch_space_mb = mb;
                        }
                    }
                });
            }),
            3 => tile_box(ui, "Hardware Drivers & Network Support", "KB/Mouse/Storage + LAN/WLAN/WAN", SECTION_BLUE, |ui| {
                ui.checkbox(&mut self.keep_wlan_wan, "Keep LAN + WLAN (Wi-Fi) + WAN/WWAN (Cellular) + USB RNDIS tethering INFs");
                ui.checkbox(&mut self.harvest_host_drivers, "Harvest host PC Storage/HID/LAN/WLAN/WAN drivers via DISM export");
                ui.checkbox(&mut self.export_host_wifi_profiles, "Export saved host Wi-Fi XML profiles (auto-connect in PE)");
            }),
            4 => tile_box(ui, "Select Rust & GitHub OSS Tools (Live Size Control)", "RAM vs USB vs Skip", SECTION_PURPLE, |ui| {
                let tools = self.catalog.as_ref().map(|c| c.tools.clone()).unwrap_or_default();
                ui.horizontal(|ui| {
                    if ui.small_button("Purely Small Preset").clicked() {
                        self.apply_profile_defaults("pe10-pure");
                    }
                    if ui.small_button("Full Hiren's USB").clicked() {
                        self.apply_profile_defaults("pe-universal-usb");
                    }
                    ui.label("Filter:");
                    ui.add(egui::TextEdit::singleline(&mut self.tool_filter).desired_width(150.0));
                });
                ui.add_space(6.0);
                let needle = self.tool_filter.trim().to_ascii_lowercase();
                egui::ScrollArea::vertical().max_height(310.0).show(ui, |ui| {
                    for t in &tools {
                        if !needle.is_empty()
                            && !t.id.to_ascii_lowercase().contains(&needle)
                            && !t.category.to_ascii_lowercase().contains(&needle)
                        {
                            continue;
                        }
                        let cur = self.tool_placements.get(&t.id).cloned().unwrap_or_else(|| "skip".into());
                        ui.horizontal(|ui| {
                            if seg_btn(ui, "RAM", cur == "ram", SECTION_PURPLE).clicked() {
                                self.tool_placements.insert(t.id.clone(), "ram".into());
                            }
                            if seg_btn(ui, "USB", cur == "usb", SECTION_TEAL).clicked() {
                                self.tool_placements.insert(t.id.clone(), "usb".into());
                            }
                            if seg_btn(ui, "Skip", cur == "skip", STATUS_WARN).clicked() {
                                self.tool_placements.remove(&t.id);
                            }
                            ui.label(
                                RichText::new(format!(
                                    "[{} | {}] {} ({} MB raw / ~{} MB WIM) — {}",
                                    t.category, t.tech, t.name, t.raw_mb, t.wim_mb, t.replaces
                                ))
                                .small(),
                            );
                        });
                    }
                });
            }),
            5 => tile_box(ui, "Output Target & Verification", "ISO, Dual USB, or Ventoy", SECTION_GREEN, |ui| {
                ui.horizontal(|ui| {
                    for m in wizard::MEDIA_TARGETS {
                        if seg_btn(ui, &m.to_ascii_uppercase(), self.media_target == m, SECTION_GREEN).clicked() {
                            self.media_target = m.to_string();
                        }
                    }
                });
                ui.add_space(8.0);
                ui.checkbox(&mut self.verify_qemu, "Enable QEMU + OVMF UEFI smoke boot check");
            }),
            _ => tile_box(ui, "Review Plan & Stage Build", "Write plan.json & generate scripts", SECTION_GREEN, |ui| {
                ui.horizontal(|ui| {
                    ui.label("Plan JSON:");
                    ui.text_edit_singleline(&mut self.plan_path);
                    ui.label("Out Folder:");
                    ui.add(egui::TextEdit::singleline(&mut self.out_dir).hint_text("<plan>.winpe"));
                });
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui.button("Preview Analysis").clicked() {
                        self.preview_plan();
                    }
                    if ui.button("Save Plan").clicked() {
                        self.save_plan();
                    }
                    if seg_btn(ui, "Save & Stage Build >", true, SECTION_GREEN).clicked() && self.save_plan() && self.stage_build() {
                        self.stage = Stage::Build;
                        self.build_step = 1;
                    }
                });
            }),
        }

        ui.add_space(6.0);
        ui.horizontal(|ui| {
            if ui.add_enabled(self.wizard_step > 0, egui::Button::new("< Back")).clicked() {
                self.wizard_step -= 1;
            }
            if self.wizard_step + 1 < STEPS.len()
                && seg_btn(ui, &format!("Next: {} >", STEPS[self.wizard_step + 1]), true, SECTION_TEAL).clicked()
            {
                self.wizard_step += 1;
            }
        });
    }

    fn ui_build(&mut self, ui: &mut egui::Ui) {
        const STEPS: [&str; 2] = ["1. Stage Artifacts", "2. Verify Output"];
        step_bar(ui, &STEPS, &mut self.build_step, SECTION_GREEN, SECTION_GREEN_BG);
        if self.build_step == 0 {
            tile_box(ui, "Stage & Pre-Bake Offline WinPE Build", "All tools installed before boot", SECTION_GREEN, |ui| {
                ui.label("During host build (NOT after WinPE boots): downloads & SHA-256 checks selected GitHub tools, audits PE32+ x64, extracts RAM tools into X:\\Tools inside boot.wim (with WinPEShell.exe in System32), and installs USB tools into Y:\\Tools.");
                ui.add_space(4.0);
                ui.label(RichText::new("WinPEShell.exe (bin\\pe-payload\\WinPEShell.exe) is embedded inside boot.wim automatically as the on-PE shell — nothing downloads after WinPE boots.").color(TEXT_DIM).small());
                ui.add_space(8.0);
                if seg_btn(ui, "Stage Build Now", true, SECTION_GREEN).clicked() && self.stage_build() {
                    self.build_step = 1;
                }
            });
        } else {
            tile_box(ui, "Verify Staged WinPE Folder", "Manifest check", SECTION_BLUE, |ui| {
                if seg_btn(ui, "Verify Manifest & Files", true, SECTION_BLUE).clicked() {
                    self.verify_build();
                }
            });
        }
    }

    fn ui_tools(&mut self, ui: &mut egui::Ui) {
        const STEPS: [&str; 2] = ["1. Host Diagnostics", "2. Catalog Checks"];
        step_bar(ui, &STEPS, &mut self.tools_step, SECTION_PURPLE, SECTION_PURPLE_BG);
        if self.tools_step == 0 {
            tile_box(ui, "ADK / DISM / wimlib / QEMU Readiness", "Host Doctor", SECTION_PURPLE, |ui| {
                if seg_btn(ui, "Run Doctor", true, SECTION_PURPLE).clicked() {
                    self.run_doctor();
                }
            });
        } else {
            tile_box(ui, "Verify All Safety Invariants & Driver Allowlists", "Self-Checks", SECTION_TEAL, |ui| {
                if seg_btn(ui, "Run Self-Checks", true, SECTION_TEAL).clicked() {
                    self.run_self_tests();
                }
            });
        }
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1180.0, 780.0])
            .with_min_inner_size([880.0, 600.0]),
        ..Default::default()
    };
    eframe::run_native(
        "WinPERust Builder",
        options,
        Box::new(|_cc| Ok(Box::new(WinPeBuilderApp::default()))),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_app(dir: &Path) -> WinPeBuilderApp {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../catalog");
        let mut app = WinPeBuilderApp {
            catalog: CatalogRoot::new(root).load().map_err(|e| e.to_string()),
            source_path: r"C:\iso\winre.wim".into(),
            plan_path: dir.join("plan.json").display().to_string(),
            out_dir: dir.join("out").display().to_string(),
            ..Default::default()
        };
        app.apply_profile_defaults("pe10-pure");
        app
    }

    #[test]
    fn pure_profile_builds_stages_and_verifies_without_errors() {
        let dir = std::env::temp_dir().join("winpe-builder-gui-test");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();

        let mut app = test_app(&dir);
        assert!(app.english_only);
        assert!(app.keep_wlan_wan);
        assert!(app.show_output);
        app.show_output = false;
        assert!(!app.show_output);

        assert!(app.save_plan(), "save failed: {:?}", app.lines);
        assert!(app.stage_build(), "stage failed: {:?}", app.lines);
        app.verify_build();
        assert_eq!(app.status_kind, StatusKind::Ok, "{:?}", app.lines);
        app.run_self_tests();
        assert_eq!(app.status_kind, StatusKind::Ok, "{:?}", app.lines);

        let _ = std::fs::remove_dir_all(&dir);
    }
}
