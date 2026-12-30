use std::path::{Path, PathBuf};

use eve_wrench_core::{BackupEntry, ProfileData, Server, ServerData, SettingsEntry, profiles};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::menu::{DropdownMenu as _, PopupMenuItem};
use gpui_kit::component::{ActiveTheme as _, Sizable as _, h_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use rust_i18n::t;

use super::dialogs::{ConfirmOptions, NamePrompt, confirm};
use super::title_bar::view_action;
use super::{DraggedSettings, MainView, Source};
use crate::ui::{self, StyleExt as _};

#[derive(Clone, Copy)]
pub(super) enum Transfer {
    Copy,
    Move,
}

// The install folder is only set when a server has several.
pub(super) fn profile_label(profile: &ProfileData) -> String {
    match &profile.install {
        Some(install) => format!("{} · {install}", profile.name),
        None => profile.name.clone(),
    }
}

impl MainView {
    // Falls back to the default profile, also when the selected one is gone.
    pub(super) fn active_profile<'a>(&self, server: &'a ServerData) -> Option<&'a ProfileData> {
        let selected = self.profiles.get(&server.info.id);
        server
            .profiles
            .iter()
            .find(|p| Some(&p.path) == selected)
            .or_else(|| server.profiles.iter().find(|p| p.is_default()))
            .or(server.profiles.first())
    }

    // Second row below the server tabs: picks whose accounts and characters
    // are listed, and holds the actions for the picked profile.
    pub(super) fn render_profile_bar(
        &self,
        server: &ServerData,
        active: &ProfileData,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let id = server.info.id;
        let mut profiles: Vec<&ProfileData> = server.profiles.iter().collect();
        profiles.sort_by_key(|p| !p.is_default());

        let theme = cx.theme();
        let (fg, muted, active_bg, hover_bg) = (
            theme.foreground,
            theme.muted_foreground,
            theme.muted,
            theme.muted.opacity(0.5),
        );
        let drop_bg = ui::target_color().opacity(0.25);
        let chips: Vec<AnyElement> = profiles
            .into_iter()
            .map(|profile| {
                let selected = profile.path == active.path;
                let path = profile.path.clone();
                h_flex()
                    .id(SharedString::from(format!("profile-{}", profile.path)))
                    .flex_none()
                    .h(px(26.))
                    .px_2()
                    .gap_1p5()
                    .rounded(px(6.))
                    .cursor_pointer()
                    .text_xs()
                    .font_medium()
                    .map(|this| {
                        if selected {
                            this.bg(active_bg).text_color(fg)
                        } else {
                            this.text_color(muted)
                                .hover(move |s| s.bg(hover_bg).text_color(fg))
                        }
                    })
                    .child(profile_label(profile))
                    .child(ui::count_label(
                        profile.accounts.len() + profile.characters.len(),
                        cx,
                    ))
                    // Dropping a row from another profile moves it here
                    .can_drop({
                        let path = path.clone();
                        move |value, _, _| {
                            value
                                .downcast_ref::<DraggedSettings>()
                                .is_some_and(|dragged| {
                                    matches!(&dragged.0, Source::Entry(entry)
                                    if Path::new(&entry.path).parent() != Some(Path::new(&path)))
                                })
                        }
                    })
                    .drag_over::<DraggedSettings>(move |style, _, _, _| {
                        style.bg(drop_bg).text_color(fg)
                    })
                    .on_drop(cx.listener({
                        let profile = profile.clone();
                        move |this, dragged: &DraggedSettings, window, cx| {
                            if let Source::Entry(entry) = &dragged.0 {
                                this.transfer_to_profile(
                                    Transfer::Move,
                                    entry.clone(),
                                    profile.clone(),
                                    window,
                                    cx,
                                )
                            }
                        }
                    }))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.select_profile(id, path.clone());
                        cx.notify();
                    }))
                    .into_any_element()
            })
            .collect();

        // New profiles go next to the shown one, which matters when a server
        // has several install folders
        let server_path = Path::new(&active.path).parent().map(Path::to_path_buf);
        h_flex()
            .flex_none()
            .h(px(40.))
            .px_3()
            .gap_2()
            .border_b_1()
            .border_color(cx.theme().border)
            .child(
                h_flex()
                    .id("profile-chips")
                    .flex_1()
                    .min_w_0()
                    .gap_1()
                    .overflow_x_scroll()
                    .children(chips),
            )
            .children(server_path.map(|server_path| {
                Button::new("new-profile")
                    .ghost()
                    .xsmall()
                    .icon(IconName::Plus)
                    .label(t!("profiles.new").to_string())
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.create_profile(id, server_path.clone(), window, cx)
                    }))
            }))
            .child(self.render_profile_menu(id, active, cx))
    }

    fn select_profile(&mut self, server: Server, path: String) {
        self.profiles.insert(server, path);
        self.alias_edit = None;
        self.browser_scroll.set_offset(point(px(0.), px(0.)));
    }

    fn render_profile_menu(
        &self,
        server: Server,
        profile: &ProfileData,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let view = cx.entity().downgrade();
        let profile = profile.clone();
        Button::new("profile-menu")
            .ghost()
            .xsmall()
            .icon(IconName::Ellipsis)
            .dropdown_menu_with_anchor(Anchor::TopRight, move |menu, _, _| {
                let (copied, renamed, deleted) =
                    (profile.clone(), profile.clone(), profile.clone());
                menu.item(
                    PopupMenuItem::new(t!("profiles.duplicate").to_string())
                        .icon(IconName::Copy)
                        .on_click(view_action(&view, move |this, window, cx| {
                            this.duplicate_profile(server, copied.clone(), window, cx)
                        })),
                )
                .item(
                    PopupMenuItem::new(t!("profiles.rename").to_string())
                        .icon(IconName::Pencil)
                        .disabled(profile.is_default())
                        .on_click(view_action(&view, move |this, window, cx| {
                            this.rename_profile(server, renamed.clone(), window, cx)
                        })),
                )
                .separator()
                .item(
                    PopupMenuItem::new(t!("actions.delete").to_string())
                        .icon(IconName::Trash)
                        .disabled(profile.is_default())
                        .on_click(view_action(&view, move |this, window, cx| {
                            this.delete_profile(deleted.clone(), window, cx)
                        })),
                )
            })
    }

    // Runs a profile job and reports how it went. `done` runs before the
    // rescan, so a profile selected there shows up with the new data.
    fn run_profile_job<T: Send + 'static>(
        &mut self,
        success: (SharedString, SharedString),
        window: &mut Window,
        cx: &mut Context<Self>,
        job: impl FnOnce() -> Result<T, String> + Send + 'static,
        done: impl FnOnce(&mut Self, T) + 'static,
    ) {
        self.run_job(
            window,
            cx,
            move |_| job(),
            move |this, result, window, cx| match result {
                Ok(value) => {
                    done(this, value);
                    ui::notify_success(success.0, success.1, window, cx)
                }
                Err(e) => ui::notify_error(t!("toast.profileFailed"), e, window, cx),
            },
        );
    }

    fn create_profile(
        &mut self,
        server: Server,
        server_path: PathBuf,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.prompt_name(
            NamePrompt {
                title: t!("profiles.new").into(),
                description: t!("profiles.newDesc").into(),
                placeholder: t!("profiles.name").into(),
                value: "".into(),
                ok_text: t!("dialog.create").into(),
            },
            window,
            cx,
            move |this, name, window, cx| {
                let server_path = server_path.clone();
                this.run_profile_job(
                    (
                        t!("toast.profileCreated").into(),
                        t!("toast.profileCreatedDesc", name = name).into(),
                    ),
                    window,
                    cx,
                    move || profiles::create(&server_path, &name),
                    move |this, path| {
                        this.select_profile(server, path.to_string_lossy().into_owned())
                    },
                );
            },
        );
    }

    fn duplicate_profile(
        &mut self,
        server: Server,
        profile: ProfileData,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.prompt_name(
            NamePrompt {
                title: t!("profiles.duplicate").into(),
                description: t!("profiles.duplicateDesc", name = profile.name).into(),
                placeholder: t!("profiles.name").into(),
                value: format!("{} 2", profile.name).into(),
                ok_text: t!("dialog.create").into(),
            },
            window,
            cx,
            move |this, name, window, cx| {
                let path = PathBuf::from(&profile.path);
                this.run_profile_job(
                    (
                        t!("toast.profileCreated").into(),
                        t!("toast.profileCreatedDesc", name = name).into(),
                    ),
                    window,
                    cx,
                    move || profiles::duplicate(&path, &name),
                    move |this, path| {
                        this.select_profile(server, path.to_string_lossy().into_owned())
                    },
                );
            },
        );
    }

    fn rename_profile(
        &mut self,
        server: Server,
        profile: ProfileData,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.prompt_name(
            NamePrompt {
                title: t!("profiles.rename").into(),
                description: t!("profiles.renameDesc", name = profile.name).into(),
                placeholder: t!("profiles.name").into(),
                value: profile.name.clone().into(),
                ok_text: t!("profiles.rename").into(),
            },
            window,
            cx,
            move |this, name, window, cx| {
                let path = PathBuf::from(&profile.path);
                this.run_profile_job(
                    (
                        t!("toast.profileRenamed").into(),
                        t!("toast.profileRenamedDesc", old = profile.name, name = name).into(),
                    ),
                    window,
                    cx,
                    move || profiles::rename(&path, &name),
                    move |this, path| {
                        this.select_profile(server, path.to_string_lossy().into_owned())
                    },
                );
            },
        );
    }

    fn delete_profile(
        &mut self,
        profile: ProfileData,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let view = cx.entity().downgrade();
        confirm(
            ConfirmOptions {
                title: t!("profiles.delete").into(),
                description: t!("profiles.deleteDesc", name = profile.name).into(),
                ok_text: t!("dialog.delete").into(),
                destructive: true,
            },
            window,
            cx,
            move |window, cx| {
                let path = PathBuf::from(&profile.path);
                let success = (
                    t!("toast.profileDeleted").into(),
                    t!("toast.profileDeletedDesc", name = profile.name).into(),
                );
                view.update(cx, |this, cx| {
                    this.run_profile_job(
                        success,
                        window,
                        cx,
                        move || profiles::delete(&path),
                        |_, _| {},
                    )
                })
                .ok();
            },
        );
    }

    pub(super) fn transfer_to_profile(
        &mut self,
        transfer: Transfer,
        entry: SettingsEntry,
        profile: ProfileData,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let (name, target) = (&entry.display_name, &profile.name);
        let success = match transfer {
            Transfer::Copy => (
                t!("toast.profileEntryCopied").into(),
                t!(
                    "toast.profileEntryCopiedDesc",
                    name = name,
                    profile = target
                )
                .into(),
            ),
            Transfer::Move => (
                t!("toast.profileEntryMoved").into(),
                t!("toast.profileEntryMovedDesc", name = name, profile = target).into(),
            ),
        };
        self.run_profile_job(
            success,
            window,
            cx,
            move || {
                let (source, target) = (Path::new(&entry.path), Path::new(&profile.path));
                match transfer {
                    Transfer::Copy => profiles::add_entry(source, target),
                    Transfer::Move => profiles::move_entry(source, target),
                }
            },
            |_, _| {},
        );
    }

    pub(super) fn restore_original(
        &mut self,
        backup: BackupEntry,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let view = cx.entity().downgrade();
        let name = backup
            .original_name
            .clone()
            .unwrap_or_else(|| backup.original_id.clone());
        confirm(
            ConfirmOptions {
                title: t!("dialog.restoreBackup").into(),
                description: t!(
                    "dialog.restoreOriginalDesc",
                    backup = backup.name,
                    name = name,
                    profile = backup.profile_name().unwrap_or_default()
                )
                .into(),
                ok_text: t!("dialog.restore").into(),
                destructive: true,
            },
            window,
            cx,
            move |window, cx| {
                let (backup, name) = (backup.clone(), name.clone());
                view.update(cx, |this, cx| {
                    let safety_name = this.auto_backup(cx).then_some(name);
                    let success = t!("toast.backupRestoredDesc", name = backup.name).to_string();
                    this.run_job(
                        window,
                        cx,
                        move |_| profiles::restore_original(&backup, safety_name.as_deref()),
                        move |_, result, window, cx| match result {
                            Ok(()) => {
                                ui::notify_success(t!("toast.backupRestored"), success, window, cx)
                            }
                            Err(e) => ui::notify_error(t!("toast.restoreFailed"), e, window, cx),
                        },
                    );
                })
                .ok();
            },
        );
    }
}
