//! Character select: up to 6 slots in two rows of three, create / delete /
//! play, settings, log out.

use crate::gfx::{self, rgb, rgba};
use crate::charsprite::{self, Anim};
use crate::render::{self, Camera};
use crate::screens::{create::CreateScreen, login::LoginScreen, play::PlayScreen};
use crate::settings_panel::SettingsPanel;
use crate::widgets::{self, ButtonStyle, Ui};
use crate::{App, Go, Screen, REPLY_WAIT};
use galebound_core::net::{ClientMsg, ServerMsg};
use galebound_core::save::MAX_CHARACTERS;
use galebound_core::world::{self, Theme};
use macroquad::prelude::{is_key_pressed, KeyCode};

pub struct SelectScreen {
    selected: usize,
    confirm_delete: bool,
    settings: Option<SettingsPanel>,
    error: Option<String>,
}

impl SelectScreen {
    pub fn new(_app: &App) -> Self {
        SelectScreen { selected: 0, confirm_delete: false, settings: None, error: None }
    }

    pub fn with_error(app: &App, e: impl Into<String>) -> Self {
        let mut s = Self::new(app);
        s.error = Some(e.into());
        s
    }

    pub fn select_slot(&mut self, i: usize) {
        self.selected = i;
    }

    pub fn select_last(&mut self, app: &App) {
        self.selected = app.account.as_ref().map(|a| a.characters.len().saturating_sub(1)).unwrap_or(0);
    }

    pub fn frame(&mut self, app: &mut App) -> Go {
        gfx::begin_frame(rgb(120, 180, 240));
        let t = app.time as f32;
        render::background(Theme::Town, &Camera { x: t * 20.0, y: 0.0 }, t);
        gfx::clear_cam();
        gfx::rect(0.0, 0.0, gfx::VW, gfx::VH, rgba(20, 30, 60, 70));

        let Some(acc) = app.account.as_ref() else {
            return Go::To(Screen::Login(LoginScreen::new(app)));
        };
        if app.connection_lost() {
            app.account = None;
            app.net = None;
            return Go::To(Screen::Login(LoginScreen::with_error(app, "Lost connection to the server.")));
        }
        // Messages that arrive while browsing (e.g. signed in elsewhere).
        if let Some(n) = app.net.as_mut() {
            for m in n.poll() {
                if let galebound_core::net::ServerMsg::Error { text } = m {
                    app.account = None;
                    app.net = None;
                    return Go::To(Screen::Login(LoginScreen::with_error(app, text)));
                }
            }
        }
        let server = app.net.as_ref().map(|n| n.addr.clone()).unwrap_or_default();
        let chars = acc.characters.clone();
        let email = acc.email.clone();
        if self.selected >= chars.len().max(1) {
            self.selected = chars.len().saturating_sub(1);
        }

        let mut ui = Ui::begin();
        if self.confirm_delete || self.settings.is_some() {
            ui.enabled = false;
        }

        gfx::text_centered_outlined("Choose Your Character", gfx::VW * 0.5, 34.0, 40.0, rgb(255, 244, 200));
        gfx::text_centered_outlined(&format!("Signed in as {}  on  {}", email, server), gfx::VW * 0.5, 84.0, 17.0, rgb(230, 240, 255));

        // Slots: two rows of three.
        const PER_ROW: usize = 3;
        let rows_n = MAX_CHARACTERS.div_ceil(PER_ROW);
        let slot_w = 300.0;
        let gap = 26.0;
        let total = PER_ROW as f32 * slot_w + (PER_ROW as f32 - 1.0) * gap;
        let x0 = (gfx::VW - total) * 0.5;
        let sy = 100.0;
        let sh = 226.0;
        let row_gap = 12.0;
        let mut go_create = false;
        for i in 0..MAX_CHARACTERS {
            let (col, row) = (i % PER_ROW, i / PER_ROW);
            let x = x0 + col as f32 * (slot_w + gap);
            let py = sy + row as f32 * (sh + row_gap);
            let sel = i == self.selected && i < chars.len();
            if sel {
                gfx::rrect(x - 6.0, py - 6.0, slot_w + 12.0, sh + 12.0, 18.0, widgets::gold());
            }
            widgets::panel(x, py, slot_w, sh);
            if let Some(c) = chars.get(i) {
                let info = c.class.info();
                // Pedestal + character
                gfx::ellipse(x + slot_w * 0.5, py + 154.0, 62.0, 14.0, 0.0, rgba(120, 90, 60, 60));
                let frame = charsprite::frame_for_loop(Anim::Idle, t + i as f32 * 0.3);
                let weapon = c.inventory.equipped(galebound_core::items::EquipSlot::Weapon).and_then(|d| galebound_core::items::weapon_art(d.id));
                let look = crate::windows::gear_look_save(&c.look, c);
                render::char_ui(&look, weapon, Anim::Idle, frame, x + slot_w * 0.5, py + 152.0, 1.5, false);
                widgets::title(&c.name, x + slot_w * 0.5, py + 156.0, 22.0);
                let class_line = match c.job {
                    Some(j) => format!("Lv.{} {}", c.level, j.name()),
                    None => format!("Lv.{} {}", c.level, info.name),
                };
                gfx::text_centered(&class_line, x + slot_w * 0.5, py + 184.0, 17.0, widgets::accent());
                let map_name = world::load_map(&c.map).map(|m| m.name).unwrap_or("Unknown");
                let hrs = c.play_seconds / 3600;
                let mins = (c.play_seconds / 60) % 60;
                gfx::text_centered(&format!("{}  -  {}h {:02}m", map_name, hrs, mins), x + slot_w * 0.5, py + 206.0, 13.0, widgets::ink_soft());
                if ui.enabled && ui.clicked && gfx::mouse_in(x, py, slot_w, sh) {
                    self.selected = i;
                }
            } else {
                widgets::title("Empty Slot", x + slot_w * 0.5, py + 72.0, 22.0);
                if widgets::button(&ui, x + 50.0, py + 112.0, slot_w - 100.0, 46.0, "+ Create", ButtonStyle::Primary, true) {
                    go_create = true;
                }
            }
        }
        if go_create {
            return Go::To(Screen::Create(CreateScreen::new(app)));
        }

        // Keyboard selection: left and right walk the slots, up and down
        // jump a row.
        if ui.enabled && !chars.is_empty() {
            let last = chars.len() - 1;
            if is_key_pressed(KeyCode::Left) || is_key_pressed(KeyCode::A) {
                self.selected = self.selected.saturating_sub(1);
            }
            if is_key_pressed(KeyCode::Right) || is_key_pressed(KeyCode::D) {
                self.selected = (self.selected + 1).min(last);
            }
            if is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::W) {
                self.selected = self.selected.saturating_sub(PER_ROW);
            }
            if is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::S) {
                self.selected = (self.selected + PER_ROW).min(last);
            }
        }

        // Bottom bar
        let by = sy + rows_n as f32 * (sh + row_gap);
        let has = !chars.is_empty();
        if widgets::button(&ui, gfx::VW * 0.5 - 130.0, by, 260.0, 56.0, "Enter World", ButtonStyle::Primary, has)
            || (ui.enabled && has && is_key_pressed(KeyCode::Enter))
        {
            let idx = self.selected.min(chars.len() - 1);
            let reply = match app.net.as_mut() {
                Some(n) => n.request(&ClientMsg::Enter { slot: idx as u32 }, REPLY_WAIT, |m| matches!(m, ServerMsg::Entered { .. })),
                None => Err("Not connected".into()),
            };
            match reply {
                Ok(ServerMsg::Entered { id, day }) => return Go::To(Screen::Play(Box::new(PlayScreen::new(app, idx, id, day)))),
                Ok(_) => {}
                Err(e) => self.error = Some(e),
            }
        }
        if widgets::button(&ui, gfx::VW * 0.5 + 150.0, by + 8.0, 170.0, 42.0, "Delete", ButtonStyle::Danger, has) {
            self.confirm_delete = true;
        }
        if widgets::button(&ui, gfx::VW * 0.5 - 320.0, by + 8.0, 170.0, 42.0, "Controls", ButtonStyle::Secondary, true) {
            self.settings = Some(SettingsPanel::new());
        }
        if widgets::button(&ui, 24.0, gfx::VH - 64.0, 150.0, 40.0, "Log Out", ButtonStyle::Secondary, true) {
            app.account = None;
            app.net = None;
            return Go::To(Screen::Login(LoginScreen::new(app)));
        }
        if widgets::button(&ui, gfx::VW - 174.0, gfx::VH - 64.0, 150.0, 40.0, "Quit Game", ButtonStyle::Secondary, true) {
            app.quit = true;
        }

        if self.confirm_delete {
            let name = chars.get(self.selected).map(|c| c.name.clone()).unwrap_or_default();
            let ui = Ui::begin();
            gfx::rect(0.0, 0.0, gfx::VW, gfx::VH, rgba(10, 14, 30, 170));
            let (px, py, pw, ph) = (390.0, 240.0, 500.0, 220.0);
            widgets::panel(px, py, pw, ph);
            widgets::title(&format!("Delete {}?", name), px + pw * 0.5, py + 34.0, 28.0);
            gfx::text_centered("This cannot be undone.", px + pw * 0.5, py + 80.0, 18.0, widgets::danger());
            if widgets::button(&ui, px + 40.0, py + ph - 76.0, 190.0, 46.0, "Keep", ButtonStyle::Secondary, true) || is_key_pressed(KeyCode::Escape) {
                self.confirm_delete = false;
            }
            if widgets::button(&ui, px + pw - 230.0, py + ph - 76.0, 190.0, 46.0, "Delete forever", ButtonStyle::Danger, true) {
                if let Err(e) = app.account_request(ClientMsg::DeleteChar { slot: self.selected as u32 }) {
                    self.error = Some(e);
                }
                self.selected = 0;
                self.confirm_delete = false;
            }
        }

        if let Some(panel) = &mut self.settings {
            let mut settings = app.account.as_ref().map(|a| a.settings.clone()).unwrap_or_default();
            let (changed, close) = panel.frame(&mut settings);
            if changed {
                if let Some(acc) = app.account.as_mut() {
                    acc.settings = settings;
                }
                app.save_settings();
            }
            if close {
                self.settings = None;
            }
        }
        if let Some(e) = self.error.as_ref().or(app.save_error.as_ref()) {
            gfx::text_centered_outlined(e, gfx::VW * 0.5, gfx::VH - 30.0, 15.0, widgets::danger());
        }
        Go::Stay
    }
}
