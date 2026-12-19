//! Settings' Account card in the glass look, as the mockup's: who plays now (a big head, the
//! name, how), and the Microsoft card beside it with its white Sign in with Microsoft button.
//!
//! Not in the mockup, kept in its patterns: the Microsoft accounts already signed in (in the
//! Microsoft card, with Play as, Refresh and Sign out), the sign-in's code, progress and problems.

use super::*;
use crate::glass_ui::{self as ui, white, Tone};
use horizon_theme::glass::{ink, radius};

impl Launcher {
    pub(super) fn glass_account(&mut self, cx: &mut Context<Self>) -> Div {
        let wide = self.window_width >= crate::glass_home::WIDE;
        // Signed out, "who plays" would only repeat the Microsoft card's call to sign in.
        if self.accounts.selected().is_none() {
            return div().child(self.glass_microsoft_card(cx).w_full());
        }
        let left = self.glass_who_plays();
        let right = self.glass_microsoft_card(cx);
        if wide {
            div()
                .flex()
                .flex_row()
                .gap(px(8.))
                .child(left.flex_1().min_w(px(280.)).p(px(20.)))
                .child(right.flex_none().w(px(360.)))
        } else {
            div()
                .flex()
                .flex_col()
                .gap(px(16.))
                .child(left.w_full().min_w_0().p(px(20.)))
                .child(right.w_full())
        }
    }

    /// The player now.
    fn glass_who_plays(&self) -> Div {
        let t = self.theme;
        let (uuid, name, status) = match self.accounts.selected() {
            Some(a) => (
                Some(a.uuid.clone()),
                a.name.clone(),
                (
                    if a.kind.microsoft() {
                        Tone::Live
                    } else {
                        Tone::Warn
                    },
                    tr(a.kind.header_label()),
                ),
            ),
            None => (
                None,
                tr("Sign in with Microsoft").to_string(),
                (Tone::Off, tr(account::NEEDS_OWNER)),
            ),
        };
        let head = div()
            .flex_none()
            .size(px(56.))
            .rounded(px(14.))
            .overflow_hidden()
            .child(
                self.profile_heads
                    .draw(uuid.as_deref(), 56., self.scale, &t),
            );
        let header = div().flex().items_center().gap(px(16.)).child(head).child(
            div()
                .flex()
                .flex_col()
                .min_w_0()
                .gap(px(10.))
                .child(
                    div()
                        .font_family(horizon_theme::glass::DISPLAY_FONT)
                        .font_weight(FontWeight::SEMIBOLD)
                        // A compact summary: the top bar and the account rows name the
                        // player too, so this is no page headline.
                        .text_size(px(22.))
                        .line_height(px(28.))
                        .text_color(white(ink::FULL))
                        .truncate()
                        .child(name),
                )
                .child(
                    div()
                        .flex()
                        .items_start()
                        .gap(px(8.))
                        .child(ui::dot(status.0).mt(px(7.)))
                        .child(
                            ui::text(14., FontWeight::NORMAL, 0.65)
                                .flex_1()
                                .min_w_0()
                                .line_height(px(21.))
                                .child(status.1),
                        ),
                ),
        );

        div().flex().flex_col().child(header)
    }

    /// The Microsoft card: the accounts signed in here, then adding one (the mockup's card).
    fn glass_microsoft_card(&mut self, cx: &mut Context<Self>) -> Div {
        let t = self.theme;
        let modes = self.glass_sign_in_modes(cx);
        if self.sign_in_mode != SignInMode::Microsoft {
            return self.glass_local_sign_in(Some(modes), cx);
        }
        let has_accounts = !self.accounts.accounts.is_empty();
        let (rows, _) = if has_accounts {
            ui::flat_rows(|| self.microsoft_rows(cx))
        } else {
            (div(), 0)
        };
        let (title, detail, action) = self.sign_in_parts(cx);
        let configured = account::client_id().is_some();
        let idle = self.sign_in_state.is_none()
            || matches!(self.sign_in_state, Some(SignInState::Done(_)));
        let first = !has_accounts && self.sign_in_target.is_none();
        let heading = if first {
            tr("Play online with your Microsoft account").to_string()
        } else {
            title
        };
        let note: AnyElement = if first && configured && self.sign_in_state.is_none() {
            div()
                .child(tr(
                    "Sign in with the account that owns Minecraft: Java Edition. Your name and \
                     skin come along to online servers, like in other launchers.",
                ))
                .into_any_element()
        } else {
            detail.into_any_element()
        };
        // Adding an account is the mockup's white button; signing one in again, the code and
        // the waiting keep their own buttons.
        let button: Option<AnyElement> = if configured && idle && self.sign_in_target.is_none() {
            Some(
                keyboard(
                    div()
                        .id("glass-sign-in")
                        .flex()
                        .items_center()
                        .justify_center()
                        .gap(px(10.))
                        .h(px(48.))
                        .w_full()
                        .mt(px(24.))
                        .rounded(px(radius::ROW))
                        .bg(gpui::white())
                        // On a light plate, Microsoft's white button keeps an edge.
                        .when(ui::light(), |d| d.border_1().border_color(ui::white(0.15)))
                        .cursor_pointer()
                        .hover(|s| s.opacity(0.9))
                        .font_family(horizon_theme::glass::FONT)
                        .text_size(px(15.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(gpui::rgb(0x100a1f))
                        .child(microsoft::logo(18.))
                        .child(tr("Sign in with Microsoft")),
                    &t,
                )
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.start_sign_in();
                    cx.notify();
                }))
                .into_any_element(),
            )
        } else {
            action.map(|a| div().mt(px(20.)).child(a).into_any_element())
        };
        div()
            .flex()
            .flex_col()
            .rounded(px(16.))
            .bg(white(0.045))
            .border_1()
            .border_color(white(ui::edge::REST))
            .p(px(24.))
            .child(modes.mb(px(18.)))
            .when(has_accounts, |d| {
                d.child(rows.mx(px(-16.)).mt(px(-16.)).mb(px(16.)))
            })
            .child(microsoft::logo(36.))
            .child(
                div()
                    .mt(px(20.))
                    .font_family(horizon_theme::glass::DISPLAY_FONT)
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_size(px(22.))
                    .line_height(px(27.5))
                    .text_color(white(ink::FULL))
                    .child(heading),
            )
            .child(
                ui::text(14., FontWeight::NORMAL, 0.65)
                    .mt(px(8.))
                    .line_height(px(21.7))
                    .child(note),
            )
            .children(button)
            .when(configured, |d| {
                d.child(
                    ui::text(12., FontWeight::NORMAL, 0.45)
                        .mt(px(12.))
                        .line_height(px(18.))
                        .child(tr(
                            "Microsoft's own page opens in your browser. Horizon never sees your \
                             password.",
                        )),
                )
            })
    }

    /// 登录方式的三选一：微软账户、外置登录（authlib-injector / Yggdrasil）、离线登录。
    pub(crate) fn glass_sign_in_modes(&self, cx: &mut Context<Self>) -> Div {
        let mut row = div().flex().flex_row().items_center().gap(px(6.));
        for (index, (mode, label)) in [
            (SignInMode::Microsoft, "Microsoft account"),
            (SignInMode::Yggdrasil, "Third-party sign-in"),
            (SignInMode::Offline, "Offline account"),
        ]
        .into_iter()
        .enumerate()
        {
            let chosen = self.sign_in_mode == mode;
            row = row.child(
                div()
                    .id(("sign-in-mode", index))
                    .h(px(32.))
                    .px(px(14.))
                    .flex()
                    .items_center()
                    .rounded(px(999.))
                    .cursor_pointer()
                    .bg(white(if chosen { 0.16 } else { 0.05 }))
                    .font_family(horizon_theme::glass::FONT)
                    .text_size(px(13.))
                    .font_weight(if chosen {
                        FontWeight::SEMIBOLD
                    } else {
                        FontWeight::NORMAL
                    })
                    .text_color(white(if chosen { 0.95 } else { 0.6 }))
                    .child(tr(label))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.sign_in_mode = mode;
                        this.local_sign_in = None;
                        cx.notify();
                    })),
            );
        }
        row
    }

    /// 外置登录与离线登录的卡片：字段、说明和提交按钮。
    pub(crate) fn glass_local_sign_in(
        &self,
        modes: Option<Div>,
        cx: &mut Context<Self>,
    ) -> Div {
        let yggdrasil = self.sign_in_mode == SignInMode::Yggdrasil;
        let heading = if yggdrasil {
            tr("Sign in with an outside Yggdrasil server")
        } else {
            tr("Play with an offline account")
        };
        let note = if yggdrasil {
            tr(
                "For servers that use authlib-injector or an outside Yggdrasil sign-in. Enter the \
                 API address of the sign-in server, then the account's email (or name) and \
                 password: Horizon asks that server only, never Mojang.",
            )
        } else {
            tr(
                "An offline account plays single-player worlds and offline servers. Nothing is \
                 checked anywhere: the name alone makes it, so anyone can use it.",
            )
        };
        let mut card = div().flex().flex_col();
        if modes.is_some() {
            card = card
                .rounded(px(16.))
                .bg(white(0.045))
                .border_1()
                .border_color(white(ui::edge::REST))
                .p(px(24.));
        }
        let mut card = card
            .when_some(modes, |d, modes| d.child(modes.mb(px(18.))))
            .child(
                div()
                    .font_family(horizon_theme::glass::DISPLAY_FONT)
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_size(px(22.))
                    .line_height(px(27.5))
                    .text_color(white(ink::FULL))
                    .child(heading),
            )
            .child(
                ui::text(14., FontWeight::NORMAL, 0.65)
                    .mt(px(8.))
                    .line_height(px(21.7))
                    .child(note),
            );
        if yggdrasil {
            card = card
                .child(self.yggdrasil_presets(cx))
                .child(self.login_field(
                    "yggdrasil-api",
                    "Sign-in API address",
                    "https://littleskin.cn/api/yggdrasil",
                    false,
                    self.yggdrasil_api_focused,
                    &self.yggdrasil_api,
                    |this| &mut this.yggdrasil_api,
                    &self.yggdrasil_api_focus,
                    cx,
                ))
                .child(self.login_field(
                    "yggdrasil-user",
                    "Email or username",
                    "",
                    false,
                    self.yggdrasil_user_focused,
                    &self.yggdrasil_user,
                    |this| &mut this.yggdrasil_user,
                    &self.yggdrasil_user_focus,
                    cx,
                ))
                .child(self.login_field(
                    "yggdrasil-password",
                    "Password",
                    "",
                    true,
                    self.yggdrasil_password_focused,
                    &self.yggdrasil_password,
                    |this| &mut this.yggdrasil_password,
                    &self.yggdrasil_password_focus,
                    cx,
                ));
        } else {
            card = card.child(self.login_field(
                "offline-name",
                "Minecraft name",
                "Steve",
                false,
                self.offline_name_focused,
                &self.offline_name,
                |this| &mut this.offline_name,
                &self.offline_name_focus,
                cx,
            ));
        }
        if let Some(result) = &self.local_sign_in {
            let (tone, said) = match result {
                Ok(name) => (
                    ui::live(),
                    trf("{name} can play now.", &[("name", name)]),
                ),
                Err(why) => (ui::danger(), why.clone()),
            };
            card = card.child(
                div()
                    .mt(px(14.))
                    .font_family(horizon_theme::glass::FONT)
                    .text_size(px(13.))
                    .line_height(px(19.))
                    .text_color(tone)
                    .child(said),
            );
        }
        let label = if yggdrasil {
            tr("Sign in")
        } else {
            tr("Add the offline account")
        };
        card.child(
            keyboard(
                div()
                    .id("glass-local-sign-in")
                    .flex()
                    .items_center()
                    .justify_center()
                    .h(px(48.))
                    .w_full()
                    .mt(px(24.))
                    .rounded(px(radius::ROW))
                    .bg(gpui::white())
                    .when(ui::light(), |d| d.border_1().border_color(ui::white(0.15)))
                    .cursor_pointer()
                    .hover(|s| s.opacity(0.9))
                    .font_family(horizon_theme::glass::FONT)
                    .text_size(px(15.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(gpui::rgb(0x100a1f))
                    .child(label),
                &self.theme,
            )
            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                this.submit_local_sign_in(cx);
                cx.notify();
            })),
        )
    }

    /// 外置登录下方的常用服务器：LittleSkin、MUA、Blessing Skin，点一下填好地址；
    /// 想用别的站，直接在下面的地址框里手填。
    fn yggdrasil_presets(&self, cx: &mut Context<Self>) -> Div {
        let current = self
            .yggdrasil_api
            .text()
            .trim()
            .trim_end_matches('/')
            .to_ascii_lowercase();
        let mut row = div().flex().flex_row().flex_wrap().gap(px(6.));
        for (index, (name, url)) in account::YGGDRASIL_PRESETS.iter().enumerate() {
            let chosen = current == url.trim_end_matches('/').to_ascii_lowercase();
            row = row.child(
                div()
                    .id(("yggdrasil-preset", index))
                    .h(px(30.))
                    .px(px(12.))
                    .flex()
                    .items_center()
                    .rounded(px(999.))
                    .cursor_pointer()
                    .bg(white(if chosen { 0.16 } else { 0.05 }))
                    .border_1()
                    .border_color(white(if chosen { 0.4 } else { ui::edge::REST }))
                    .font_family(horizon_theme::glass::FONT)
                    .text_size(px(12.5))
                    .text_color(white(if chosen { 0.95 } else { 0.65 }))
                    .child(tr(*name))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.yggdrasil_api.set((*url).to_string());
                        this.local_sign_in = None;
                        cx.notify();
                    })),
            );
        }
        div()
            .mt(px(16.))
            .flex()
            .flex_col()
            .gap(px(8.))
            .child(
                ui::text(13., FontWeight::MEDIUM, 0.6).child(tr("Common third-party servers")),
            )
            .child(row)
            .child(ui::text(12., FontWeight::NORMAL, 0.45).child(tr(
                "Pick one, or type another server's API address below.",
            )))
    }

    /// 一个外置/离线登录的输入框：标签、方框与按键处理。
    #[allow(clippy::too_many_arguments)]
    fn login_field(
        &self,
        id: &'static str,
        label: &'static str,
        placeholder: &'static str,
        mask: bool,
        focused: bool,
        edit: &line_edit::LineEdit,
        edit_of: fn(&mut Launcher) -> &mut line_edit::LineEdit,
        focus: &FocusHandle,
        cx: &mut Context<Self>,
    ) -> Div {
        let t = self.theme;
        let focus = focus.clone();
        let clicked = focus.clone();
        let field = div()
            .id(id)
            .track_focus(&focus)
            .child(crate::pad_nav::field(&focus))
            .flex()
            .items_center()
            .w_full()
            .h(px(42.))
            .px(px(12.))
            .overflow_hidden()
            .rounded(px(radius::ROW))
            .border_1()
            .border_color(if focused { t.accent } else { white(0.1) })
            .bg(white(0.04))
            .font_family(horizon_theme::glass::FONT)
            .text_size(px(14.))
            .cursor_text()
            .child(line_edit::content(edit, &t, focused, false, mask, placeholder))
            .on_click(cx.listener(move |_this, _: &ClickEvent, window, cx| {
                window.focus(&clicked, cx);
                cx.notify();
            }))
            .on_key_down(cx.listener(move |this, ev: &KeyDownEvent, window, cx| {
                match line_edit::handle(edit_of(this), ev, cx) {
                    // 回车就是按下登录按钮。
                    line_edit::Key::Enter => this.submit_local_sign_in(cx),
                    line_edit::Key::Escape => window.blur(cx),
                    line_edit::Key::Pass => return,
                    _ => {}
                }
                cx.stop_propagation();
                cx.notify();
            }));
        div()
            .flex()
            .flex_col()
            .mt(px(8.))
            .child(
                ui::text(12., FontWeight::MEDIUM, 0.55)
                    .line_height(px(18.))
                    .child(tr(label)),
            )
            .child(line_edit::mouse(field, cx, edit_of))
    }

    /// 提交外置登录或离线登录，把账号存进 `accounts.json`。
    pub(crate) fn submit_local_sign_in(&mut self, cx: &mut Context<Self>) {
        let result = match self.sign_in_mode {
            SignInMode::Microsoft => return,
            SignInMode::Yggdrasil => account::sign_in_yggdrasil(
                self.yggdrasil_api.text(),
                self.yggdrasil_user.text(),
                self.yggdrasil_password.text(),
            ),
            SignInMode::Offline => account::sign_in_offline(self.offline_name.text()),
        };
        let result = result.and_then(|(account, secrets)| {
            self.accounts
                .add(account::store(), account.clone(), &secrets)?;
            self.accounts.save()?;
            self.yggdrasil_password = line_edit::LineEdit::new(String::new(), 128, 44);
            Ok(account.name)
        });
        self.owner = Some(self.accounts.has_owner(account::store()));
        if result.is_ok() {
            self.sign_in_mode = SignInMode::Microsoft;
        }
        self.local_sign_in = Some(result);
        cx.notify();
    }
}

