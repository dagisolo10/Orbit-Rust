use gpui::prelude::FluentBuilder;
use gpui::*;
use orbit_core::{ScanResult, partition, types, utils, walk};
use std::collections::HashSet;
use std::path::{Path, PathBuf};

// -------------------- React UI Palette --------------------

const VOID_BG: u32 = 0x0a0a0c;
const RAIL_BG: u32 = 0x0c0c0f;
const PANEL_BG: u32 = 0x111115;
const ROW_HOVER: u32 = 0x16161b;
const SURFACE_2: u32 = 0x17171c;
const BORDER_DARK: u32 = 0x1f1f26;
const BORDER_BRIGHT: u32 = 0x2c2c36;

const TEXT_WHITE: u32 = 0xf4f4f6;
const TEXT_DIM: u32 = 0x8e8e9a;
const TEXT_FAINT: u32 = 0x5c5c68;

const RED_ACCENT: u32 = 0xe11d48;
const RED_SOFT_BG: u32 = 0x2a1017;
const GREEN_ONLINE: u32 = 0x22c55e;
const BLUE_TAG: u32 = 0x38bdf8;

#[derive(Clone, Copy, PartialEq, Eq)]
enum ActiveTab {
    Projects,
    Workspaces,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ViewMode {
    List,
    Grid,
}

// -------------------- State Components --------------------

struct ProjectView {
    projects: Vec<(PathBuf, orbit_core::Package)>,
    view_mode: ViewMode,
    favorites: HashSet<PathBuf>,
}

struct WorkspaceView {
    workspaces: Vec<(PathBuf, orbit_core::Workspace)>,
    expanded: HashSet<PathBuf>,
    view_mode: ViewMode,
}

struct App {
    root_path: String,
    active_tab: ActiveTab,
    view_mode: ViewMode,
    project_count: usize,
    workspace_count: usize,
    projects: Entity<ProjectView>,
    workspaces: Entity<WorkspaceView>,
}

// -------------------- Helpers --------------------

fn initials_for(name: &str) -> String {
    let clean: String = name.chars().filter(|c| c.is_ascii_alphanumeric()).collect();
    if clean.is_empty() {
        "PK".to_string()
    } else {
        clean.chars().take(2).collect::<String>().to_uppercase()
    }
}

fn short_location(path: &Path) -> String {
    let s = path.display().to_string();
    let parts: Vec<&str> = s.split('/').filter(|p| !p.is_empty()).collect();
    if parts.len() > 3 {
        format!(".../{}", parts[parts.len() - 3..].join("/"))
    } else {
        s
    }
}

fn mono_label(text: impl Into<SharedString>, color: u32) -> Div {
    div()
        .text_xs()
        .font_weight(FontWeight::MEDIUM)
        .text_color(rgb(color))
        .child(text.into())
}

// -------------------- Project View --------------------

impl Render for ProjectView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .w_full()
            .flex()
            .flex_col()
            .child(if self.view_mode == ViewMode::List {
                div()
                    .w_full()
                    .rounded_md()
                    .bg(rgb(PANEL_BG))
                    .border_1()
                    .border_color(rgb(BORDER_DARK))
                    .flex()
                    .flex_col()
                    // Table Header
                    .child(
                        div()
                            .w_full()
                            .px_4()
                            .py_2p5()
                            .border_b_1()
                            .border_color(rgb(BORDER_DARK))
                            .flex()
                            .items_center()
                            .child(div().w(px(340.0)).child(mono_label("PROJECT", TEXT_FAINT)))
                            .child(div().w(px(260.0)).child(mono_label("STACK", TEXT_FAINT)))
                            .child(div().flex_1().child(mono_label("LOCATION", TEXT_FAINT)))
                            .child(
                                div()
                                    .w(px(80.0))
                                    .flex()
                                    .justify_end()
                                    .child(mono_label("ACTIONS", TEXT_FAINT)),
                            ),
                    )
                    // Rows
                    .children(self.projects.iter().map(|(path, pkg)| {
                        let is_fav = self.favorites.contains(path);
                        let fav_path = path.clone();

                        div()
                            .w_full()
                            .px_4()
                            .py_3()
                            .border_b_1()
                            .border_color(rgb(BORDER_DARK))
                            .hover(|s| s.bg(rgb(ROW_HOVER)))
                            .flex()
                            .items_center()
                            // PROJECT col
                            .child(
                                div()
                                    .w(px(340.0))
                                    .flex()
                                    .items_center()
                                    .gap_3()
                                    .child(
                                        div()
                                            .w(px(28.0))
                                            .h(px(28.0))
                                            .rounded_sm()
                                            .bg(rgb(SURFACE_2))
                                            .border_1()
                                            .border_color(rgb(BORDER_BRIGHT))
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .text_xs()
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(rgb(BLUE_TAG))
                                            .child(initials_for(&pkg.name)),
                                    )
                                    .child(
                                        div()
                                            .flex()
                                            .flex_col()
                                            .child(
                                                div()
                                                    .text_sm()
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .text_color(rgb(TEXT_WHITE))
                                                    .child(pkg.name.clone()),
                                            )
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .text_color(rgb(TEXT_FAINT))
                                                    .child(format!("v{}", pkg.version)),
                                            ),
                                    ),
                            )
                            // STACK col
                            .child(
                                div().w(px(260.0)).flex().items_center().gap_2().child(
                                    div()
                                        .px_2()
                                        .py_0p5()
                                        .rounded_sm()
                                        .bg(rgb(SURFACE_2))
                                        .border_1()
                                        .border_color(rgb(BORDER_BRIGHT))
                                        .flex()
                                        .items_center()
                                        .gap_1p5()
                                        .child(
                                            div()
                                                .w(px(6.0))
                                                .h(px(6.0))
                                                .rounded_full()
                                                .bg(rgb(RED_ACCENT)),
                                        )
                                        .child(
                                            div()
                                                .text_xs()
                                                .font_weight(FontWeight::MEDIUM)
                                                .text_color(rgb(TEXT_WHITE))
                                                .child("Rust"),
                                        ),
                                ),
                            )
                            // LOCATION col
                            .child(
                                div()
                                    .flex_1()
                                    .text_xs()
                                    .text_color(rgb(TEXT_FAINT))
                                    .overflow_hidden()
                                    .child(short_location(path)),
                            )
                            // ACTIONS col
                            .child(
                                div()
                                    .w(px(80.0))
                                    .flex()
                                    .items_center()
                                    .justify_end()
                                    .gap_2()
                                    .child(
                                        div()
                                            .id(SharedString::from(format!(
                                                "fav-{}",
                                                path.display()
                                            )))
                                            .px_1p5()
                                            .py_0p5()
                                            .rounded_sm()
                                            .cursor_pointer()
                                            .hover(|s| s.bg(rgb(SURFACE_2)))
                                            .text_xs()
                                            .text_color(rgb(if is_fav {
                                                RED_ACCENT
                                            } else {
                                                TEXT_DIM
                                            }))
                                            .child(if is_fav { "★" } else { "☆" })
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                if !this.favorites.insert(fav_path.clone()) {
                                                    this.favorites.remove(&fav_path);
                                                }
                                                cx.notify();
                                            })),
                                    )
                                    .child(mono_label("⋮", TEXT_DIM)),
                            )
                    }))
                    .into_any_element()
            } else {
                // GRID VIEW
                div()
                    .w_full()
                    .flex()
                    .flex_wrap()
                    .gap_3()
                    .children(self.projects.iter().map(|(path, pkg)| {
                        div()
                            .w(px(300.0))
                            .p_4()
                            .rounded_md()
                            .bg(rgb(PANEL_BG))
                            .border_1()
                            .border_color(rgb(BORDER_DARK))
                            .hover(|s| s.bg(rgb(ROW_HOVER)).border_color(rgb(BORDER_BRIGHT)))
                            .flex()
                            .flex_col()
                            .gap_2()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap_2p5()
                                            .child(
                                                div()
                                                    .w(px(26.0))
                                                    .h(px(26.0))
                                                    .rounded_sm()
                                                    .bg(rgb(SURFACE_2))
                                                    .border_1()
                                                    .border_color(rgb(BORDER_BRIGHT))
                                                    .flex()
                                                    .items_center()
                                                    .justify_center()
                                                    .text_xs()
                                                    .font_weight(FontWeight::BOLD)
                                                    .text_color(rgb(BLUE_TAG))
                                                    .child(initials_for(&pkg.name)),
                                            )
                                            .child(
                                                div()
                                                    .text_sm()
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .text_color(rgb(TEXT_WHITE))
                                                    .child(pkg.name.clone()),
                                            ),
                                    )
                                    .child(mono_label(format!("v{}", pkg.version), TEXT_DIM)),
                            )
                            .child(mono_label(short_location(path), TEXT_FAINT))
                    }))
                    .into_any_element()
            })
    }
}

// -------------------- Workspace View --------------------

impl Render for WorkspaceView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .w_full()
            .flex()
            .flex_col()
            .gap_2p5()
            .children(self.workspaces.iter().enumerate().map(|(idx, (path, ws))| {
                let ws_code = format!("WS-{:02}", idx + 1);
                let ws_name = path
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into_owned();
                let is_open = self.expanded.contains(path);
                let toggle_path = path.clone();

                div()
                    .w_full()
                    .rounded_md()
                    .bg(rgb(PANEL_BG))
                    .border_1()
                    .border_color(rgb(if is_open { BORDER_BRIGHT } else { BORDER_DARK }))
                    .flex()
                    .flex_col()
                    // Accordion Header Row
                    .child(
                        div()
                            .id(SharedString::from(format!("ws-{}", path.display())))
                            .w_full()
                            .px_4()
                            .py_3()
                            .cursor_pointer()
                            .hover(|s| s.bg(rgb(ROW_HOVER)))
                            .flex()
                            .items_center()
                            .justify_between()
                            .on_click(cx.listener(move |this, _, _, cx| {
                                if !this.expanded.insert(toggle_path.clone()) {
                                    this.expanded.remove(&toggle_path);
                                }
                                cx.notify();
                            }))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_3()
                                    .child(mono_label(ws_code, TEXT_FAINT))
                                    .child(
                                        div()
                                            .w(px(30.0))
                                            .h(px(30.0))
                                            .rounded_sm()
                                            .bg(rgb(SURFACE_2))
                                            .border_1()
                                            .border_color(rgb(BORDER_BRIGHT))
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .text_xs()
                                            .text_color(rgb(TEXT_DIM))
                                            .child("❖"),
                                    )
                                    .child(
                                        div()
                                            .flex()
                                            .flex_col()
                                            .child(
                                                div()
                                                    .text_sm()
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .text_color(rgb(TEXT_WHITE))
                                                    .child(ws_name),
                                            )
                                            .child(mono_label(
                                                path.display().to_string(),
                                                TEXT_FAINT,
                                            )),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_3()
                                    .child(mono_label(
                                        format!("{} PROJECTS", ws.packages.len()),
                                        TEXT_DIM,
                                    ))
                                    .child(mono_label(if is_open { "⌄" } else { "›" }, TEXT_DIM))
                                    .child(mono_label("⋮", TEXT_DIM)),
                            ),
                    )
                    // Expanded Member Packages
                    .when(is_open, |el| {
                        el.child(
                            div()
                                .w_full()
                                .border_t_1()
                                .border_color(rgb(BORDER_DARK))
                                .bg(rgb(VOID_BG))
                                .flex()
                                .flex_col()
                                .children(ws.packages.iter().map(|pkg| {
                                    div()
                                        .w_full()
                                        .px_6()
                                        .py_2p5()
                                        .border_b_1()
                                        .border_color(rgb(BORDER_DARK))
                                        .hover(|s| s.bg(rgb(ROW_HOVER)))
                                        .flex()
                                        .items_center()
                                        .justify_between()
                                        .child(
                                            div()
                                                .flex()
                                                .items_center()
                                                .gap_3()
                                                .child(
                                                    div()
                                                        .w(px(24.0))
                                                        .h(px(24.0))
                                                        .rounded_sm()
                                                        .bg(rgb(SURFACE_2))
                                                        .border_1()
                                                        .border_color(rgb(BORDER_BRIGHT))
                                                        .flex()
                                                        .items_center()
                                                        .justify_center()
                                                        .text_xs()
                                                        .font_weight(FontWeight::BOLD)
                                                        .text_color(rgb(BLUE_TAG))
                                                        .child(initials_for(&pkg.name)),
                                                )
                                                .child(
                                                    div()
                                                        .text_sm()
                                                        .text_color(rgb(TEXT_WHITE))
                                                        .child(pkg.name.clone()),
                                                ),
                                        )
                                        .child(mono_label(format!("v{}", pkg.version), TEXT_FAINT))
                                })),
                        )
                    })
            }))
    }
}

// -------------------- App Shell --------------------

impl App {
    fn set_view_mode(&mut self, mode: ViewMode, cx: &mut Context<Self>) {
        self.view_mode = mode;
        self.projects.update(cx, |p, cx| {
            p.view_mode = mode;
            cx.notify();
        });
        self.workspaces.update(cx, |w, cx| {
            w.view_mode = mode;
            cx.notify();
        });
        cx.notify();
    }

    fn nav_item(
        &self,
        id: &'static str,
        icon: &'static str,
        label: &'static str,
        badge: Option<String>,
        tab: ActiveTab,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let active = self.active_tab == tab;

        div()
            .id(id)
            .w_full()
            .px_3()
            .py_2()
            .rounded_md()
            .cursor_pointer()
            .bg(rgb(if active { RED_SOFT_BG } else { RAIL_BG }))
            .border_1()
            .border_color(rgb(if active { RED_ACCENT } else { RAIL_BG }))
            .hover(|s| s.bg(rgb(if active { RED_SOFT_BG } else { ROW_HOVER })))
            .flex()
            .items_center()
            .justify_between()
            .on_click(cx.listener(move |this, _, _, cx| {
                this.active_tab = tab;
                cx.notify();
            }))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2p5()
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(if active { RED_ACCENT } else { TEXT_DIM }))
                            .child(icon),
                    )
                    .child(
                        div()
                            .text_sm()
                            .font_weight(if active {
                                FontWeight::SEMIBOLD
                            } else {
                                FontWeight::NORMAL
                            })
                            .text_color(rgb(if active { TEXT_WHITE } else { TEXT_DIM }))
                            .child(label),
                    ),
            )
            .when_some(badge, |el, b| {
                el.child(mono_label(b, if active { TEXT_WHITE } else { TEXT_FAINT }))
            })
    }
}

impl Render for App {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let is_projects = self.active_tab == ActiveTab::Projects;
        let section_tag = if is_projects {
            "● ORBIT / PROJECTS 01"
        } else {
            "● ORBIT / WORKSPACES 02"
        };
        let page_title = if is_projects {
            "Project index"
        } else {
            "Workspace groups"
        };
        let page_subtitle = if is_projects {
            "Every standalone project discovered under your configured workspace root."
        } else {
            "Monorepos and multi-package roots, with their member projects grouped together."
        };

        div()
            .size_full()
            .bg(rgb(VOID_BG))
            .text_color(rgb(TEXT_WHITE))
            .flex()
            .flex_col()
            // Top Bar
            .child(
                div()
                    .w_full()
                    .h(px(44.0))
                    .px_4()
                    .bg(rgb(RAIL_BG))
                    .border_b_1()
                    .border_color(rgb(BORDER_DARK))
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2p5()
                            .child(div().w(px(7.0)).h(px(7.0)).rounded_sm().bg(rgb(RED_ACCENT)))
                            .child(mono_label(if is_projects { "01" } else { "02" }, TEXT_DIM))
                            .child(mono_label("|", TEXT_FAINT))
                            .child(
                                div()
                                    .text_sm()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(TEXT_WHITE))
                                    .child(if is_projects {
                                        "Projects"
                                    } else {
                                        "Workspaces"
                                    }),
                            )
                            .child(mono_label(
                                if is_projects {
                                    "PROJECTS"
                                } else {
                                    "WORKSPACES"
                                },
                                TEXT_FAINT,
                            )),
                    )
                    .child(
                        div()
                            .px_3()
                            .py_1()
                            .rounded_sm()
                            .bg(rgb(PANEL_BG))
                            .border_1()
                            .border_color(rgb(BORDER_BRIGHT))
                            .child(mono_label("↻ RESCAN", TEXT_DIM)),
                    ),
            )
            // Middle Workspace: Sidebar + Main Content
            .child(
                div()
                    .flex_1()
                    .w_full()
                    .flex()
                    .overflow_hidden()
                    // Left Sidebar
                    .child(
                        div()
                            .w(px(236.0))
                            .h_full()
                            .bg(rgb(RAIL_BG))
                            .border_r_1()
                            .border_color(rgb(BORDER_DARK))
                            .p_3()
                            .flex()
                            .flex_col()
                            .justify_between()
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap_3()
                                    // Brand Header
                                    .child(
                                        div()
                                            .px_2()
                                            .py_1()
                                            .flex()
                                            .items_center()
                                            .gap_2p5()
                                            .child(
                                                div()
                                                    .w(px(30.0))
                                                    .h(px(30.0))
                                                    .rounded_md()
                                                    .bg(rgb(PANEL_BG))
                                                    .border_1()
                                                    .border_color(rgb(BORDER_BRIGHT))
                                                    .flex()
                                                    .items_center()
                                                    .justify_center()
                                                    .text_sm()
                                                    .text_color(rgb(TEXT_WHITE))
                                                    .child("◎"),
                                            )
                                            .child(
                                                div()
                                                    .flex()
                                                    .flex_col()
                                                    .child(
                                                        div()
                                                            .text_sm()
                                                            .font_weight(FontWeight::BOLD)
                                                            .text_color(rgb(TEXT_WHITE))
                                                            .child("O R B I T"),
                                                    )
                                                    .child(mono_label(
                                                        "LOCAL WORKSPACE",
                                                        TEXT_FAINT,
                                                    )),
                                            ),
                                    )
                                    // Nav Items
                                    .child(
                                        div()
                                            .flex()
                                            .flex_col()
                                            .gap_1()
                                            .child(self.nav_item(
                                                "nav-projects",
                                                "▤",
                                                "Projects",
                                                Some(if self.project_count > 99 {
                                                    "99+".to_string()
                                                } else {
                                                    self.project_count.to_string()
                                                }),
                                                ActiveTab::Projects,
                                                cx,
                                            ))
                                            .child(self.nav_item(
                                                "nav-workspaces",
                                                "❖",
                                                "Workspaces",
                                                Some(self.workspace_count.to_string()),
                                                ActiveTab::Workspaces,
                                                cx,
                                            )),
                                    ),
                            )
                            // Sidebar Footer Root Box
                            .child(
                                div()
                                    .p_2p5()
                                    .rounded_md()
                                    .bg(rgb(PANEL_BG))
                                    .border_1()
                                    .border_color(rgb(BORDER_DARK))
                                    .flex()
                                    .flex_col()
                                    .gap_1()
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .justify_between()
                                            .child(mono_label("● ROOT", TEXT_DIM))
                                            .child(mono_label("ONLINE", GREEN_ONLINE)),
                                    )
                                    .child(mono_label(
                                        short_location(Path::new(&self.root_path)),
                                        TEXT_FAINT,
                                    )),
                            ),
                    )
                    // Main Content Area
                    .child(
                        div()
                            .id("main-scroll")
                            .flex_1()
                            .h_full()
                            .overflow_y_scroll()
                            .p_6()
                            .flex()
                            .flex_col()
                            .gap_5()
                            // Page Title + Action Buttons
                            .child(
                                div()
                                    .w_full()
                                    .flex()
                                    .items_end()
                                    .justify_between()
                                    .gap_4()
                                    .child(
                                        div()
                                            .flex()
                                            .flex_col()
                                            .gap_1()
                                            .child(mono_label(section_tag, RED_ACCENT))
                                            .child(
                                                div()
                                                    .text_2xl()
                                                    .font_weight(FontWeight::BOLD)
                                                    .text_color(rgb(TEXT_WHITE))
                                                    .child(page_title),
                                            )
                                            .child(
                                                div()
                                                    .text_sm()
                                                    .text_color(rgb(TEXT_DIM))
                                                    .child(page_subtitle),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap_2()
                                            .child(
                                                div()
                                                    .px_3()
                                                    .py_1p5()
                                                    .rounded_sm()
                                                    .bg(rgb(RED_ACCENT))
                                                    .text_xs()
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .text_color(rgb(TEXT_WHITE))
                                                    .child(if is_projects {
                                                        "⊕ Change folder"
                                                    } else {
                                                        "⇕ Expand all"
                                                    }),
                                            )
                                            .child(
                                                div()
                                                    .px_3()
                                                    .py_1p5()
                                                    .rounded_sm()
                                                    .bg(rgb(PANEL_BG))
                                                    .border_1()
                                                    .border_color(rgb(BORDER_BRIGHT))
                                                    .text_xs()
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .text_color(rgb(TEXT_WHITE))
                                                    .child(if is_projects {
                                                        "↻ Re-scan"
                                                    } else {
                                                        "✕ Collapse all"
                                                    }),
                                            ),
                                    ),
                            )
                            // Filter / Search / View Mode Strip
                            .child(
                                div()
                                    .w_full()
                                    .px_3()
                                    .py_2()
                                    .rounded_md()
                                    .bg(rgb(PANEL_BG))
                                    .border_1()
                                    .border_color(rgb(BORDER_DARK))
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .gap_3()
                                    .child(mono_label(
                                        if is_projects {
                                            format!(
                                                "INDEX {} / {}",
                                                self.project_count, self.project_count
                                            )
                                        } else {
                                            format!("GROUPS {}", self.workspace_count)
                                        },
                                        TEXT_DIM,
                                    ))
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap_2()
                                            .child(
                                                div()
                                                    .w(px(260.0))
                                                    .px_2p5()
                                                    .py_1()
                                                    .rounded_sm()
                                                    .bg(rgb(VOID_BG))
                                                    .border_1()
                                                    .border_color(rgb(BORDER_DARK))
                                                    .flex()
                                                    .items_center()
                                                    .justify_between()
                                                    .child(mono_label(
                                                        if is_projects {
                                                            "⌕ Search projects..."
                                                        } else {
                                                            "⌕ Search workspaces..."
                                                        },
                                                        TEXT_FAINT,
                                                    ))
                                                    .child(mono_label("Ctrl K", TEXT_FAINT)),
                                            )
                                            .child(
                                                div()
                                                    .px_2p5()
                                                    .py_1()
                                                    .rounded_sm()
                                                    .bg(rgb(VOID_BG))
                                                    .border_1()
                                                    .border_color(rgb(BORDER_DARK))
                                                    .child(mono_label("⇅ Name (A-Z)", TEXT_DIM)),
                                            )
                                            // GRID / LIST switcher
                                            .child(
                                                div()
                                                    .rounded_sm()
                                                    .bg(rgb(VOID_BG))
                                                    .border_1()
                                                    .border_color(rgb(BORDER_DARK))
                                                    .flex()
                                                    .items_center()
                                                    .child(
                                                        div()
                                                            .id("btn-grid")
                                                            .px_2()
                                                            .py_1()
                                                            .cursor_pointer()
                                                            .bg(rgb(
                                                                if self.view_mode == ViewMode::Grid
                                                                {
                                                                    SURFACE_2
                                                                } else {
                                                                    VOID_BG
                                                                },
                                                            ))
                                                            .child(mono_label("⊞ GRID", TEXT_DIM))
                                                            .on_click(cx.listener(
                                                                |this, _, _, cx| {
                                                                    this.set_view_mode(
                                                                        ViewMode::Grid,
                                                                        cx,
                                                                    );
                                                                },
                                                            )),
                                                    )
                                                    .child(
                                                        div()
                                                            .id("btn-list")
                                                            .px_2()
                                                            .py_1()
                                                            .cursor_pointer()
                                                            .bg(rgb(
                                                                if self.view_mode == ViewMode::List
                                                                {
                                                                    SURFACE_2
                                                                } else {
                                                                    VOID_BG
                                                                },
                                                            ))
                                                            .child(mono_label("☰ LIST", TEXT_WHITE))
                                                            .on_click(cx.listener(
                                                                |this, _, _, cx| {
                                                                    this.set_view_mode(
                                                                        ViewMode::List,
                                                                        cx,
                                                                    );
                                                                },
                                                            )),
                                                    ),
                                            ),
                                    ),
                            )
                            // Active Tab Body
                            .child(if is_projects {
                                self.projects.clone().into_any_element()
                            } else {
                                self.workspaces.clone().into_any_element()
                            }),
                    ),
            )
            // Bottom Telemetry Bar
            .child(
                div()
                    .w_full()
                    .h(px(28.0))
                    .px_4()
                    .bg(rgb(RAIL_BG))
                    .border_t_1()
                    .border_color(rgb(BORDER_DARK))
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_3()
                            .child(mono_label("● ROOT", TEXT_DIM))
                            .child(mono_label(self.root_path.clone(), TEXT_WHITE))
                            .child(mono_label(format!("PRJ {}", self.project_count), TEXT_DIM))
                            .child(mono_label(format!("WS {}", self.workspace_count), TEXT_DIM)),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_3()
                            .child(mono_label("LAST JUST NOW", TEXT_FAINT))
                            .child(mono_label("UI  -  100%  +", TEXT_DIM))
                            .child(mono_label("● READY", GREEN_ONLINE)),
                    ),
            )
    }
}

// -------------------- Entry point --------------------

fn main() {
    let Some(root_dir) = utils::get_root_directory(&["Projects"]) else {
        eprintln!("Could not determine home directory.");
        return;
    };

    let config = types::ScanConfig {
        languages: vec![types::Language::Rust],
    };

    let mut scan_result = ScanResult::default();

    walk(
        Path::new(&root_dir),
        &utils::get_language_marker(&config),
        &mut scan_result,
    );

    partition(&mut scan_result);

    let mut projects: Vec<_> = scan_result.projects.into_iter().collect();
    let mut workspaces: Vec<_> = scan_result.workspaces.into_iter().collect();

    projects.sort_by(|a, b| a.0.cmp(&b.0));
    workspaces.sort_by(|a, b| a.0.cmp(&b.0));

    let root_path = Path::new(&root_dir).display().to_string();
    let project_count = projects.len();
    let workspace_count = workspaces.len();

    gpui_ce_platform::application().run(move |cx| {
        let root_path = root_path.clone();

        cx.open_window(WindowOptions::default(), move |_, cx| {
            let projects = cx.new(|_| ProjectView {
                projects,
                view_mode: ViewMode::List,
                favorites: HashSet::new(),
            });
            let workspaces = cx.new(|_| WorkspaceView {
                workspaces,
                expanded: HashSet::new(),
                view_mode: ViewMode::List,
            });

            cx.new(|_| App {
                root_path: root_path.clone(),
                active_tab: ActiveTab::Projects,
                view_mode: ViewMode::List,
                project_count,
                workspace_count,
                projects,
                workspaces,
            })
        })
        .expect("open window");

        cx.activate(true);
    });
}
