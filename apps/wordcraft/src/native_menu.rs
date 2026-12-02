//! The macOS application menu uses the same About dialog as File › About. In the classic window
//! the classic menus (File to Help) follow it in the system menu bar.

use craft::menu::{CommandRef, Gate, Item, ItemRole, Layout, LayoutOptions, Menu, MenuBar, MenuRole, NativeMenu, mac_layout};
use serde_json::json;
use wordcraft_ui_egui::{WordApp, i18n};

fn app_name() -> &'static str {
    if crate::edition::classic() { "WordCraft Classic" } else { "WordCraft" }
}

fn about() -> &'static str {
    if crate::edition::classic() { "About WordCraft Classic" } else { "About WordCraft" }
}

/// The application menu, with `tr` the translation of an English string, followed by `classic`'s
/// menus when the classic window shows.
pub(super) fn layout(tr: &dyn Fn(&'static str) -> String, classic: Option<&MenuBar>) -> Layout {
    let about = Item::new(CommandRef::with_params("ui.dialog", json!({"name": "about"})), tr(about())).role(ItemRole::About);
    let mut menus = vec![Menu::new(app_name(), vec![about.into()]).role(MenuRole::App)];
    menus.extend(classic.map(|bar| bar.menus.clone()).unwrap_or_default());
    let bar = MenuBar::new(menus);
    // `mac_layout` words About as the template; WordCraft's catalogs translate the whole label.
    let label = |s: &'static str| tr(if s == "About {app}" { about() } else { s });
    let mut layout = mac_layout(&bar, &LayoutOptions::new(app_name()).label(&label));
    // With the ribbon, WordCraft's document menus live in it; keep only the application menu.
    if classic.is_none() {
        layout.bar.menus.retain(|menu| menu.role == MenuRole::App);
    }
    layout
}

fn lang(app: &WordApp) -> i18n::Lang {
    i18n::Lang::from_pref(&app.ui.language)
}

fn layout_in(lang: i18n::Lang, classic: Option<&MenuBar>) -> Layout {
    layout(&|s| i18n::tr(lang, s).to_owned(), classic)
}

pub(super) fn install(ctx: &egui::Context, app: &WordApp) -> Option<NativeMenu> {
    let menu = craft::menu::mac::install(ctx, &layout_in(lang(app), app.classic_menus().as_ref()).bar);
    if menu.is_none() {
        log::warn!("the WordCraft application menu could not be installed");
    }
    menu
}

pub(super) fn update(menu: &mut NativeMenu, app: &mut WordApp, ctx: &egui::Context) {
    menu.set_gate(Gate::default().modal(app.dialog_host_mut().shows_modal()));
    for command in menu.take_clicks(ctx) {
        if let Err(error) = app.run(&command.id, command.params) {
            log::warn!("application menu: {error}");
        }
    }
    menu.set_gate(Gate::default().modal(app.dialog_host_mut().shows_modal()));
    let lang = lang(app);
    // The menus change with the language, and the classic menus with what they show checked: the
    // classic model, worded in the language already, is the key then.
    let clashes = match app.classic_menus() {
        Some(classic) => {
            let key = craft::ui::contract::Tracked::new(classic);
            menu.sync_with(&key, || layout_in(lang, Some(&*key)))
        }
        None => menu.sync_with(lang.code(), || layout_in(lang, None)),
    };
    for clash in clashes {
        log::warn!("application menu: {clash:?}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The catalogs translate "About WordCraft" and have no "About {app}" row.
    #[test]
    fn about_shows_the_catalogs_translation() {
        let translate = |s: &'static str| if s == "About WordCraft" { "Über WordCraft".to_owned() } else { s.to_owned() };
        let layout = layout(&translate, None);
        let about = layout.bar.items().into_iter().find(|item| item.role == Some(ItemRole::About)).unwrap();
        assert_eq!(about.label, "Über WordCraft");
    }
}
