use eve_wrench_core::window_layout::{Neocom, NeocomSide, WindowState};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::Input;
use gpui_kit::component::switch::Switch;
use gpui_kit::component::{ActiveTheme as _, Icon, Sizable as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use rust_i18n::t;

use super::model;
use super::{LayoutEditor, RectField};
use crate::ui::{self, StyleExt as _};

impl LayoutEditor {
    fn render_list_row(&self, window: &WindowState, cx: &mut Context<Self>) -> Stateful<Div> {
        let selected = self.selected.as_deref() == Some(window.key.as_str());
        let theme = cx.theme();
        let accent = ui::target_color();
        let hover = theme.muted.opacity(0.6);
        let key = window.key.clone();
        let hover_key = window.key.clone();
        let open = window.open;
        let (fg, muted) = (theme.foreground, theme.muted_foreground);
        h_flex()
            .id(SharedString::from(format!("list-{}", window.key)))
            .gap_2()
            .px_3()
            .py_1()
            .text_sm()
            .cursor_pointer()
            .map(|this| {
                if selected {
                    this.bg(accent.opacity(0.1))
                } else {
                    this.hover(move |s| s.bg(hover))
                }
            })
            // Hovering a row highlights the window on the canvas, too
            .on_hover(cx.listener(move |this, hovering: &bool, _, cx| {
                let key = Some(hover_key.clone());
                if *hovering {
                    this.hovered = key;
                } else if this.hovered == key {
                    this.hovered = None;
                }
                cx.notify();
            }))
            .child(
                Icon::new(model::icon(window))
                    .small()
                    .text_color(if selected { accent } else { muted }),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_color(if open { fg } else { muted.opacity(0.7) })
                    .child(model::display_name(window, &self.windows)),
            )
            .when(window.locked, |this| {
                this.child(Icon::new(IconName::Lock).xsmall().text_color(muted))
            })
            .on_click(cx.listener(move |this, _, window, cx| {
                // Selecting a closed window shows the closed ones
                if !open {
                    this.show_closed = true;
                }
                this.select(Some(key.clone()), window, cx);
            }))
    }

    // Windows grouped by what they're for, open ones first in each group.
    pub(super) fn render_list(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let listed: Vec<&WindowState> = self
            .windows
            .iter()
            .filter(|w| model::on_canvas(w, &self.windows) && self.in_location(w))
            .collect();

        let mut sections: Vec<Div> = Vec::new();
        for category in model::Category::ALL {
            let mut list: Vec<&WindowState> = listed
                .iter()
                .copied()
                .filter(|w| model::category(w) == category)
                .collect();
            if list.is_empty() {
                continue;
            }
            list.sort_by_cached_key(|w| {
                (
                    !w.open,
                    model::display_name(w, &self.windows).to_lowercase(),
                )
            });
            let open = list.iter().filter(|w| w.open).count();
            let title = t!(format!("layoutEditor.category.{}", category.id())).to_string();
            sections.push(
                v_flex()
                    .child(div().px_3().pt_3().pb_0p5().child(ui::section_divider(
                        title,
                        Some(format!("{open}/{}", list.len())),
                        cx,
                    )))
                    .children(list.into_iter().flat_map(|w| {
                        let mut rows = vec![self.render_list_row(w, cx).into_any_element()];
                        // A stack's tabs hang under its row, so the grouping
                        // is visible at a glance
                        if w.is_stack() {
                            for member in model::members(&self.windows, &w.key) {
                                rows.push(
                                    self.render_stack_member_row(member, cx).into_any_element(),
                                );
                            }
                        }
                        rows
                    })),
            );
        }

        v_flex()
            .id("window-list")
            .w(px(240.))
            .flex_none()
            .pb_3()
            .border_r_1()
            .border_color(cx.theme().border)
            .overflow_y_scroll()
            .children(sections)
    }

    // A stack's tab: indented under its stack's row with a hairline, the
    // click selects it (its flags are its own, its geometry is the stack's).
    // On hover an ✕ offers taking it out of the stack.
    fn render_stack_member_row(
        &self,
        window: &WindowState,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let selected = self.selected.as_deref() == Some(window.key.as_str());
        let hovered = self.hovered.as_deref() == Some(window.key.as_str());
        let theme = cx.theme();
        let accent = ui::target_color();
        let hover = theme.muted.opacity(0.6);
        let key = window.key.clone();
        let hover_key = window.key.clone();
        let close_key = key.clone();
        let open = window.open;
        let (fg, muted) = (theme.foreground, theme.muted_foreground);
        h_flex()
            .id(SharedString::from(format!("list-{}", window.key)))
            .ml_4()
            .px_3()
            .border_l_1()
            .border_color(theme.border.opacity(0.5))
            .gap_2()
            .py_0p5()
            .text_xs()
            .cursor_pointer()
            .map(|this| {
                if selected {
                    this.bg(accent.opacity(0.1))
                } else {
                    this.hover(move |s| s.bg(hover))
                }
            })
            .on_hover(cx.listener(move |this, hovering: &bool, _, cx| {
                let key = Some(hover_key.clone());
                if *hovering {
                    this.hovered = key;
                } else if this.hovered == key {
                    this.hovered = None;
                }
                cx.notify();
            }))
            .child(
                Icon::new(model::icon(window))
                    .xsmall()
                    .text_color(if selected { accent } else { muted }),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_color(if open {
                        fg.opacity(0.85)
                    } else {
                        muted.opacity(0.6)
                    })
                    .child(model::window_name(window.id())),
            )
            .when(window.locked, |this| {
                this.child(Icon::new(IconName::Lock).xsmall().text_color(muted))
            })
            .when(hovered, |this| {
                this.child(
                    Button::new("unstack-hover")
                        .ghost()
                        .xsmall()
                        .icon(IconName::X)
                        .tooltip(t!("layoutEditor.removeFromStack").to_string())
                        .on_click(cx.listener(move |this, _, window, cx| {
                            cx.stop_propagation();
                            this.unstack_from(close_key.clone(), window, cx);
                        })),
                )
            })
            .on_click(cx.listener(move |this, _, window, cx| {
                if !open {
                    this.show_closed = true;
                }
                this.select(Some(key.clone()), window, cx);
            }))
    }

    fn render_flag(
        &self,
        id: &'static str,
        label: String,
        checked: bool,
        set: fn(&mut WindowState, bool),
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        h_flex()
            .px_4()
            .py_1p5()
            .child(div().flex_1().text_sm().child(label))
            .child(
                Switch::new(id)
                    .small()
                    .checked(checked)
                    .on_click(cx.listener(move |this, checked: &bool, window, cx| {
                        let checked = *checked;
                        this.edit(window, cx, |this| {
                            this.update_selected(|w| set(w, checked));
                        });
                    })),
            )
    }

    pub(super) fn render_inspector(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let theme = cx.theme();
        let (muted, mono, border) = (
            theme.muted_foreground,
            theme.mono_font_family.clone(),
            theme.border,
        );
        let content = match self.selected_window().cloned() {
            None => div()
                .px_4()
                .py_3()
                .text_xs()
                .text_color(muted)
                .child(t!("layoutEditor.noSelection").to_string())
                .into_any_element(),
            Some(window) => {
                let screen = model::screen(&self.windows);
                let saved_on = window
                    .rect
                    .filter(|r| r.screen_width != screen.width || r.screen_height != screen.height);
                let tabs: Vec<String> = model::members(&self.windows, &window.key)
                    .iter()
                    .map(|w| model::window_name(w.id()))
                    .collect();

                v_flex()
                    .child(
                        v_flex()
                            .px_4()
                            .py_3()
                            .gap_0p5()
                            .child(
                                div()
                                    .font_medium()
                                    .child(model::display_name(&window, &self.windows)),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .font_family(mono)
                                    .text_color(muted)
                                    .child(window.id().to_string()),
                            ),
                    )
                    .when(!tabs.is_empty(), |this| {
                        this.child(
                            v_flex()
                                .px_4()
                                .pb_3()
                                .gap_1()
                                .child(ui::section_divider(
                                    t!("layoutEditor.tabs").to_string(),
                                    Some(tabs.len().to_string()),
                                    cx,
                                ))
                                .children(
                                    tabs.into_iter()
                                        .map(|tab| div().text_sm().text_color(muted).child(tab)),
                                ),
                        )
                    })
                    .child(self.render_stack_section(&window, cx))
                    .child(
                        v_flex()
                            .px_4()
                            .gap_2()
                            .child(ui::section_divider(
                                t!("layoutEditor.geometry").to_string(),
                                None,
                                cx,
                            ))
                            .child(h_flex().flex_wrap().gap_y_2().children(
                                RectField::ALL.iter().zip(&self.rect_inputs).map(
                                    |(field, input)| {
                                        h_flex()
                                            .w_1_2()
                                            .pr_2()
                                            .gap_2()
                                            .child(
                                                div()
                                                    .w(px(14.))
                                                    .text_xs()
                                                    .text_color(muted)
                                                    .child(field.label()),
                                            )
                                            .child(div().flex_1().child(Input::new(input).small()))
                                    },
                                ),
                            ))
                            .when_some(saved_on, |this, rect| {
                                this.child(
                                    div().text_xs().text_color(ui::amber(cx)).child(
                                        t!(
                                            "layoutEditor.otherScreen",
                                            width = rect.screen_width,
                                            height = rect.screen_height
                                        )
                                        .to_string(),
                                    ),
                                )
                            }),
                    )
                    .child(div().px_4().pt_4().child(ui::section_divider(
                        t!("layoutEditor.state").to_string(),
                        None,
                        cx,
                    )))
                    .child(self.render_flag(
                        "flag-open",
                        t!("layoutEditor.openFlag").to_string(),
                        window.open,
                        |w, on| w.open = on,
                        cx,
                    ))
                    .child(self.render_flag(
                        "flag-locked",
                        t!("layoutEditor.locked").to_string(),
                        window.locked,
                        |w, on| w.locked = on,
                        cx,
                    ))
                    .child(self.render_flag(
                        "flag-minimized",
                        t!("layoutEditor.minimized").to_string(),
                        window.minimized,
                        |w, on| w.minimized = on,
                        cx,
                    ))
                    .child(self.render_flag(
                        "flag-compact",
                        t!("layoutEditor.compact").to_string(),
                        window.compact.unwrap_or(self.compact_default),
                        |w, on| w.compact = Some(on),
                        cx,
                    ))
                    .child(self.render_flag(
                        "flag-light",
                        t!("layoutEditor.lightBackground").to_string(),
                        window.light_background.unwrap_or(false),
                        |w, on| w.light_background = Some(on),
                        cx,
                    ))
                    .into_any_element()
            }
        };

        v_flex()
            .id("inspector")
            .w(px(280.))
            .flex_none()
            .border_l_1()
            .border_color(border)
            .overflow_y_scroll()
            .child(content)
            .child(self.render_neocom_section(cx))
    }

    // Stack membership controls for the selected window.
    fn render_stack_section(
        &self,
        window: &WindowState,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let muted = cx.theme().muted_foreground;
        let key = window.key.clone();
        let section = if window.is_stack() {
            let stack_key = window.key.clone();
            Button::new("ungroup-stack")
                .outline()
                .small()
                .label(t!("layoutEditor.ungroupStack").to_string())
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.ungroup(stack_key.clone(), window, cx);
                }))
                .into_any_element()
        } else if let Some(parent) = window
            .stack
            .as_ref()
            .and_then(|stack| self.windows.iter().find(|w| &w.key == stack))
        {
            let name = model::display_name(parent, &self.windows);
            v_flex()
                .gap_1p5()
                .child(
                    div()
                        .text_sm()
                        .text_color(muted)
                        .child(t!("layoutEditor.inStack", name = name).to_string()),
                )
                .child(
                    Button::new("remove-from-stack")
                        .outline()
                        .small()
                        .label(t!("layoutEditor.removeFromStack").to_string())
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.unstack_from(key.clone(), window, cx);
                        })),
                )
                .into_any_element()
        } else {
            self.render_join_stacks(window, cx).into_any_element()
        };
        v_flex()
            .px_4()
            .gap_1()
            .child(ui::section_divider(
                t!("layoutEditor.stackSection").to_string(),
                None,
                cx,
            ))
            .child(section)
    }

    // The stacks a free window could join, one button each, plus creating a
    // new stack holding this window as its first tab.
    fn render_join_stacks(&self, window: &WindowState, cx: &mut Context<Self>) -> Div {
        let muted = cx.theme().muted_foreground;
        let key = window.key.clone();
        let stacks = model::joinable_stacks(&self.windows, &window.key);
        v_flex()
            .gap_1()
            .when(stacks.is_empty(), |this| {
                this.child(
                    div()
                        .text_sm()
                        .text_color(muted)
                        .child(t!("layoutEditor.noStacks").to_string()),
                )
            })
            .children(stacks.iter().map(|stack| {
                let stack_key = stack.key.clone();
                let label = model::display_name(stack, &self.windows);
                let key = key.clone();
                Button::new(SharedString::from(format!("join-{}", stack.id())))
                    .outline()
                    .small()
                    .label(label)
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.stack_to(key.clone(), stack_key.clone(), window, cx);
                    }))
            }))
            .child(
                Button::new("new-stack")
                    .outline()
                    .small()
                    .label(t!("layoutEditor.newStack").to_string())
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.new_stack_from(key.clone(), window, cx);
                    })),
            )
    }

    // The Neocom panel: side and width, applied to the layout on save.
    fn render_neocom_section(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let muted = cx.theme().muted_foreground;
        v_flex()
            .px_4()
            .pt_4()
            .pb_3()
            .gap_2()
            .child(ui::section_divider(
                t!("layoutEditor.neocom").to_string(),
                None,
                cx,
            ))
            .child(
                h_flex()
                    .gap_2()
                    .child(
                        div()
                            .w(px(52.))
                            .text_xs()
                            .text_color(muted)
                            .child(t!("layoutEditor.neocomSide").to_string()),
                    )
                    .child(ui::segmented_inline(
                        "neocom-side",
                        [
                            t!("layoutEditor.neocomLeft").to_string(),
                            t!("layoutEditor.neocomRight").to_string(),
                        ],
                        Some(match self.neocom.side {
                            NeocomSide::Left => 0,
                            NeocomSide::Right => 1,
                        }),
                        {
                            let editor = cx.entity().downgrade();
                            move |i, window, cx| {
                                editor
                                    .update(cx, |this, cx| {
                                        let side = if i == 0 {
                                            NeocomSide::Left
                                        } else {
                                            NeocomSide::Right
                                        };
                                        if this.neocom.side != side {
                                            let neocom = Neocom {
                                                side,
                                                ..this.neocom
                                            };
                                            this.edit(window, cx, |this| this.set_neocom(neocom));
                                        }
                                    })
                                    .ok();
                            }
                        },
                        cx,
                    )),
            )
            .child(
                h_flex()
                    .gap_2()
                    .child(
                        div()
                            .w(px(52.))
                            .text_xs()
                            .text_color(muted)
                            .child(t!("layoutEditor.neocomWidth").to_string()),
                    )
                    .child(
                        div()
                            .w(px(80.))
                            .child(Input::new(&self.neocom_width_input).small()),
                    ),
            )
    }
}
