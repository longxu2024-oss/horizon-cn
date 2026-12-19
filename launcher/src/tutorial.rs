//! 首次启动的新手教程：四步讲清楚这个启动器怎么用——登录、装版本、下载源、外观。
//!
//! 可以“跳过教程”，也可以勾上“不再提示”让它以后不再出现；看完了点“开始使用”同样记下。
//! 教程只是一层盖在窗口上的卡片，底下的页面照常画，所以布局和配色与欢迎页一致。
use super::*;
use crate::glass_ui::{self as ui, white};
use horizon_theme::glass::{ink, radius};

/// 教程的步数。
const STEPS: usize = 4;

/// 每一步的标题与正文（正文是若干段/行）。
fn step(index: usize) -> (&'static str, &'static str) {
    match index {
        0 => (
            "Welcome to Horizon CN",
            "A Minecraft: Java Edition launcher written in Rust. Install a version, add mods, \
             and press Play — everything is here.",
        ),
        1 => (
            "First, choose how to sign in",
            "Settings > Accounts offers three ways: a Microsoft account that owns the game, an \
             outside Yggdrasil server (LittleSkin and similar), or an offline name for \
             single-player.",
        ),
        2 => (
            "Downloads pick their own route",
            "Automatic checks whether Mojang's servers are reachable and uses the BMCLAPI mirror \
             in China when they are not. You can also choose either one by hand under Settings > \
             Network.",
        ),
        _ => (
            "Make it yours",
            "Themes, accent colours, effects and the language all live in Settings > Appearance. \
             Simplified Chinese is already on. You can come back to any of this at any time.",
        ),
    }
}

impl Launcher {
    /// 教程是否盖在窗口上：第一次启动，还没看完也没勾“不再提示”。
    pub(crate) fn tutorial_wanted(&self) -> bool {
        !self.settings.tutorial_seen
    }

    /// Escape 等同于“跳过教程”。
    pub(crate) fn tutorial_escape(&mut self) -> bool {
        if self.tutorial_wanted() {
            self.leave_tutorial(true);
            true
        } else {
            false
        }
    }

    /// 离开教程：`skipped` 时只有勾了“不再提示”才记下，否则下次启动还会看到。
    pub(crate) fn leave_tutorial(&mut self, skipped: bool) {
        if !skipped || self.tutorial_quiet {
            self.settings.tutorial_seen = true;
            self.save_settings();
        }
        self.tutorial_step = 0;
    }

    pub(crate) fn tutorial_screen(&mut self, cx: &mut Context<Self>) -> Stateful<Div> {
        let t = self.theme;
        let index = self.tutorial_step.min(STEPS - 1);
        let (title, body) = step(index);
        let head = div()
            .flex()
            .flex_col()
            .flex_none()
            .gap(px(6.))
            .px(px(28.))
            .pt(px(26.))
            .pb(px(14.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .child(ui::text(12.5, FontWeight::SEMIBOLD, 0.5).child(trf(
                        "Step {step} of {steps}",
                        &[
                            ("step", &(index + 1).to_string()),
                            ("steps", &STEPS.to_string()),
                        ],
                    ))),
            )
            .child(
                div()
                    .font_family(horizon_theme::glass::DISPLAY_FONT)
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_size(px(28.))
                    .line_height(px(34.))
                    .text_color(white(ink::FULL))
                    .child(tr(title)),
            )
            .child(ui::text(14., FontWeight::NORMAL, ink::BODY).child(tr(body)));
        let body_ = div()
            .id("tutorial-body")
            .flex()
            .flex_col()
            .gap(px(10.))
            .flex_1()
            .min_h_0()
            .px(px(28.))
            .py(px(8.))
            .overflow_y_scroll()
            .children(self.tutorial_points(index));
        let dots = div()
            .flex()
            .items_center()
            .gap(px(6.))
            .children((0..STEPS).map(|i| {
                div()
                    .size(px(7.))
                    .rounded(px(999.))
                    .bg(white(if i == index { 0.8 } else { 0.18 }))
            }));
        let quiet = self.tutorial_quiet_toggle(cx);
        let last = index + 1 == STEPS;
        let mut foot = div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(12.))
            .px(px(28.))
            .py(px(18.))
            .border_t_1()
            .border_color(white(0.1))
            .child(dots)
            .child(div().flex_1().min_w_0().child(quiet));
        if index > 0 {
            foot = foot.child(
                button("tutorial-back", tr("Back"), Kind::Secondary, &t).on_click(cx.listener(
                    |this, _: &ClickEvent, _, cx| {
                        this.tutorial_step = this.tutorial_step.saturating_sub(1);
                        cx.notify();
                    },
                )),
            );
        }
        foot = foot.child(
            button("tutorial-skip", tr("Skip tutorial"), Kind::Secondary, &t).on_click(cx.listener(
                |this, _: &ClickEvent, _, cx| {
                    this.leave_tutorial(true);
                    cx.notify();
                },
            )),
        );
        foot = foot.child(
            button(
                "tutorial-next",
                if last { "Start playing" } else { "Next" },
                Kind::Primary,
                &t,
            )
            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                if this.tutorial_step + 1 >= STEPS {
                    this.leave_tutorial(false);
                } else {
                    this.tutorial_step += 1;
                }
                cx.notify();
            })),
        );
        let card = ui::dialog_plate(radius::MODAL)
            .id("tutorial-card")
            .occlude()
            .flex()
            .flex_col()
            .w_full()
            .max_w(px(720.))
            .max_h(px(560.))
            .child(head)
            .child(body_)
            .child(foot);
        div()
            .id("tutorial")
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .p(px(24.))
            .occlude()
            .when(!self.settings.performance(), |d| {
                d.child(
                    div()
                        .absolute()
                        .top_0()
                        .left_0()
                        .size_full()
                        .opacity(0.62)
                        .child(ui::scrim_backdrop()),
                )
            })
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .bg(ui::scrim().opacity(if ui::light() { 0.2 } else { 0.4 })),
            )
            .child(card)
    }

    /// 每一步的要点行：一条小圆点加一句话。
    fn tutorial_points(&self, step: usize) -> Vec<Div> {
        let points: &[&str] = match step {
            0 => &[
                "Sign in under Settings > Accounts, then install a version from Versions.",
                "Downloads check the network and use the fastest reachable source.",
                "Press Play on Home; the game starts with the account you picked.",
            ],
            1 => &[
                "Microsoft account: owns Minecraft: Java Edition, the usual choice.",
                "Third-party sign-in: LittleSkin and other authlib-injector servers.",
                "Offline account: a name for single-player and offline servers.",
            ],
            2 => &[
                "Automatic: official servers when reachable, BMCLAPI otherwise.",
                "Manual: choose Official (Mojang) or BMCLAPI (China) yourself.",
                "Files and checksums are identical either way.",
            ],
            _ => &[
                "Themes, accent, blur and effects: Settings > Appearance.",
                "Language: Settings > General; Simplified Chinese is the default here.",
                "Everything can be changed later — nothing is permanent.",
            ],
        };
        points
            .iter()
            .map(|line| {
                div()
                    .flex()
                    .items_start()
                    .gap(px(10.))
                    .child(ui::dot(ui::Tone::Off).mt(px(7.)))
                    .child(
                        ui::text(14., FontWeight::NORMAL, ink::BODY)
                            .line_height(px(21.))
                            .child(tr(line)),
                    )
            })
            .collect()
    }

    /// “不再提示这个教程”的勾选框。
    fn tutorial_quiet_toggle(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let on = self.tutorial_quiet;
        div()
            .id("tutorial-quiet")
            .flex()
            .items_center()
            .gap(px(8.))
            .cursor_pointer()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .size(px(18.))
                    .rounded(px(5.))
                    .border_1()
                    .border_color(white(if on { 0.55 } else { 0.22 }))
                    .bg(if on { self.theme.accent } else { white(0.04) })
                    .child(ui::text(12., FontWeight::BOLD, 1.0).child("✓")),
            )
            .child(
                ui::text(13., FontWeight::NORMAL, 0.7)
                    .child(tr("Don't show this tutorial again")),
            )
            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                this.tutorial_quiet = !this.tutorial_quiet;
                cx.notify();
            }))
    }
}
