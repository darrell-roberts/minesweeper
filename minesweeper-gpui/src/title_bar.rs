//! Title bar.
use crate::{brighten, theme::Theme};
use gpui::{
    Action, AnyElement, App, Div, Entity, EventEmitter, Fill, KeyBinding, Menu, MenuItem,
    MouseButton, OperatingSystem, OwnedMenu, OwnedMenuItem, Render, SharedString, StyleRefinement,
    Svg, Window, actions, anchored, deferred, div, prelude::*, px, rems, solid_background, svg,
};
use log::info;

// Associate actions using the `actions!` macro (or `impl_actions!` macro)
actions!(title_bar, [Quit, NewGame, Scoreboard]);

pub enum TitlebarEvent {
    Restart,
    Scoreboard,
}

/// Title bar view
pub struct TitleBar {
    opened_menu: Option<SharedString>,
    title: SharedString,
}

impl EventEmitter<TitlebarEvent> for TitleBar {}

impl TitleBar {
    /// Create a new titlebar with title, minimize, maximize and close controls.
    pub fn new(_window: &mut Window, app: &mut App, title: SharedString) -> Entity<Self> {
        let entity = app.new(|_cx| Self {
            opened_menu: None,
            title,
        });

        // Add menu action handlers.
        app.on_action(quit);
        app.on_action({
            let entity = entity.clone();
            move |_: &NewGame, app| {
                app.update_entity(&entity, |_title_bar, cx| {
                    cx.emit(TitlebarEvent::Restart);
                });
            }
        });
        app.on_action({
            let entity = entity.clone();
            move |_: &Scoreboard, app| {
                app.update_entity(&entity, |_title_bar, cx| {
                    cx.emit(TitlebarEvent::Scoreboard);
                });
            }
        });

        app.bind_keys([
            KeyBinding::load("secondary-q", Box::new(Quit), None, false, None, app).unwrap(),
        ]);

        // Add menu items
        app.set_menus(build_menus());

        entity
    }

    fn render_menus(
        &self,
        window: &Window,
        cx: &gpui::Context<Self>,
        theme: Theme,
        hover: &impl Fn(StyleRefinement) -> StyleRefinement,
    ) -> impl gpui::IntoElement {
        match cx.get_menus() {
            Some(menus) => div().flex().flex_row().gap_2().children(
                menus
                    .iter()
                    .map(|menu| self.menu_button(cx, window, theme, menu, hover)),
            ),
            None => div(),
        }
    }

    fn menu_button(
        &self,
        cx: &Context<Self>,
        window: &Window,
        theme: Theme,
        menu: &OwnedMenu,
        hover: &impl Fn(StyleRefinement) -> StyleRefinement,
    ) -> impl IntoElement {
        let menu_name = menu.name.clone();
        let is_open = self
            .opened_menu
            .as_ref()
            .is_some_and(|name| name == &menu_name);

        let operating_system = cx.platform_info().os;

        div()
            .id(menu.name.clone())
            .cursor_pointer()
            .p_1()
            .gap_1()
            .on_click(cx.listener(move |title_bar, _, _window, cx| {
                title_bar.opened_menu = Some(menu_name.clone());
                cx.notify();
            }))
            .hover(hover)
            .rounded_md()
            .child(
                svg()
                    .data(include_bytes!("../../svg/open-menu.svg"))
                    .size(rems(1.))
                    .text_color(theme.text_color()),
            )
            .when(is_open, |this| {
                this.child(
                    deferred(
                        anchored()
                            .anchor(gpui::Anchor::TopLeft)
                            .snap_to_window_with_margin(px(8.))
                            .child(
                                popover(theme)
                                    .on_mouse_down_out(cx.listener(|title_bar, _, _, cx| {
                                        title_bar.opened_menu = None;
                                        cx.notify();
                                    }))
                                    .bg(theme.title_bar_bg())
                                    .items_start()
                                    .children(render_menu_items(
                                        window,
                                        theme,
                                        menu,
                                        cx.entity(),
                                        operating_system,
                                    )),
                            ),
                    )
                    .priority(2),
                )
            })
    }
}

fn render_menu_item<'a>(
    window: &'a Window,
    theme: Theme,
    menu_item: &'a OwnedMenuItem,
    title_bar_entity: Entity<TitleBar>,
    operating_system: OperatingSystem,
) -> AnyElement {
    match menu_item {
        OwnedMenuItem::Separator => div()
            .w_full()
            .h(px(1.0))
            .mt_1()
            .mb_1()
            .bg(theme.border())
            .into_any(),

        OwnedMenuItem::Submenu(owned_menu) => div()
            .p_1()
            .child(owned_menu.name.clone())
            .children(owned_menu.items.iter().map(|menu_item| {
                render_menu_item(
                    window,
                    theme,
                    menu_item,
                    title_bar_entity.clone(),
                    operating_system,
                )
            }))
            .into_any(),

        OwnedMenuItem::SystemMenu(owned_os_menu) => {
            div().p_1().child(owned_os_menu.name.clone()).into_any()
        }

        OwnedMenuItem::Action {
            name,
            action,
            os_action: _,
            checked: _,
            disabled,
        } => {
            // Look up the keystroke bound to this
            // action so we can display it like the
            // native macOS menu does.
            let keystroke = window
                .bindings_for_action(action.as_ref())
                .last()
                .map(|binding| {
                    binding
                        .keystrokes()
                        .iter()
                        .map(|key_stroke| key_stroke.display(operating_system).to_string())
                        .collect::<Vec<_>>()
                        .join(" ")
                });
            let action = action.boxed_clone();
            let title_bar_entity = title_bar_entity.clone();

            div()
                .id(name.clone())
                .flex()
                .flex_row()
                .items_center()
                .p_1()
                .w_full()
                .gap_4()
                .when_some(action_icon(action.as_ref()), |this, bytes| {
                    this.child(
                        svg()
                            .data(bytes)
                            .size(rems(1.0))
                            .text_color(theme.text_color()),
                    )
                })
                .child(name.to_string())
                .when_some(keystroke, |this, keystroke| {
                    this.child(
                        div()
                            .flex()
                            .flex_1()
                            .text_color(gpui::Rgba {
                                a: 0.6,
                                ..theme.text_color()
                            })
                            .child(keystroke)
                            .justify_end(),
                    )
                })
                .cursor_pointer()
                .hover(hover_element(theme))
                .when(!disabled, |this| {
                    this.on_click(move |_event, window, app| {
                        window.dispatch_action(action.boxed_clone(), app);
                        title_bar_entity.update(app, |title_bar, cx| {
                            title_bar.opened_menu = None;
                            cx.notify()
                        })
                    })
                })
                .into_any()
        }
    }
}

fn render_menu_items<'a>(
    window: &'a Window,
    theme: Theme,
    menu: &'a OwnedMenu,
    title_bar_entity: Entity<TitleBar>,
    operating_system: OperatingSystem,
) -> impl Iterator<Item = AnyElement> + 'a {
    menu.items.iter().map(move |menu_item| {
        render_menu_item(
            window,
            theme,
            menu_item,
            title_bar_entity.clone(),
            operating_system,
        )
    })
}

fn popover(theme: Theme) -> gpui::Stateful<Div> {
    div()
        .id("popover")
        .occlude()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .shadow_lg()
        .p_3()
        .rounded_md()
        .bg(theme.popover_bg())
        .border_1()
        .text_sm()
        .border_color(gpui::black().opacity(0.1))
}

impl Render for TitleBar {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme: Theme = window.appearance().into();

        let button_hover =
            |style: StyleRefinement| style.bg(brighten(theme.title_bar_bg().into(), 0.2));

        // macOS draws native traffic lights over the (transparent) titlebar on the
        // left, so reserve space for them and skip our own window controls.
        let is_macos = cfg!(target_os = "macos");
        // In fullscreen the traffic lights are hidden, so the inset is no longer needed.
        let reserve_traffic_lights = is_macos && !window.is_fullscreen();

        div()
            .bg(theme.title_bar_bg())
            // We only have traffic lights for macos and need to set a fixed height since
            // macos will render the traffic lights.
            .when(is_macos, |this| this.h(px(32.)))
            .p_1()
            // Inset the title so it clears the native traffic lights on macOS.
            .when(reserve_traffic_lights, |this| this.pl(px(72.)))
            .w_full()
            .flex()
            .items_center()
            .justify_between()
            .text_size(rems(1.0))
            .when(!is_macos, |this| {
                this.child(self.render_menus(window, cx, theme, &button_hover))
            })
            .child(
                div()
                    .id("title-bar-drag")
                    .flex_1()
                    .h_full()
                    // Vertically center the title so it sits on the same
                    // centerline as the native traffic lights.
                    .flex()
                    .items_center()
                    .on_mouse_down(MouseButton::Left, |event, window, _| {
                        if event.click_count > 1 {
                            window.zoom_window();
                        }
                        window.start_window_move();
                    })
                    .child(self.title.clone()),
            )
            .when(!is_macos, |this| {
                this.child(
                    div()
                        .flex()
                        .gap_2()
                        .when(window.window_controls().minimize, |this| {
                            this.child(
                                /* minimize button */
                                window_control(button_hover)
                                    .child(svg_icon(
                                        theme,
                                        include_bytes!("../../svg/minimize.svg"),
                                    ))
                                    .id("min")
                                    .on_click(|_, window, _cx| {
                                        window.minimize_window();
                                    }),
                            )
                        })
                        .when(window.window_controls().maximize, |this| {
                            this.child(
                                /* maximize button */
                                window_control(button_hover)
                                    .child(if window.is_maximized() {
                                        svg_icon(theme, include_bytes!("../../svg/restore.svg"))
                                    } else {
                                        svg_icon(theme, include_bytes!("../../svg/maximize.svg"))
                                    })
                                    .id("max")
                                    .on_click(|_, window, _| {
                                        window.zoom_window();
                                    }),
                            )
                        })
                        .child(
                            /* close button */
                            window_control(button_hover)
                                .child(svg_icon(theme, include_bytes!("../../svg/close.svg")))
                                .id("close")
                                .on_click(|_, _, cx| cx.quit()),
                        ),
                )
            })
    }
}

fn window_control(hover: impl Fn(StyleRefinement) -> StyleRefinement) -> Div {
    div()
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .border_2()
        .size(rems(2.0))
        .cursor_pointer()
        .text_align(gpui::TextAlign::Center)
        .hover(hover)
}

fn hover_element(theme: Theme) -> impl Fn(StyleRefinement) -> StyleRefinement {
    move |style| {
        style
            .bg(Fill::Color(solid_background(theme.hover())))
            .shadow_md()
            .rounded_md()
    }
}

// Define the quit function that is registered with the AppContext
fn quit(_: &Quit, cx: &mut App) {
    info!("Quiting the game");
    cx.quit();
}

fn build_menus() -> impl IntoIterator<Item = Menu> {
    [Menu::new("☰").items([
        MenuItem::action("Restart", NewGame),
        MenuItem::action("Scoreboard", Scoreboard),
        MenuItem::action("Quit", Quit),
    ])]
}

/// Get the svg icon for the given action.
fn action_icon(action: &dyn Action) -> Option<&'static [u8]> {
    Some(match true {
        _ if action.partial_eq(&NewGame) => include_bytes!("../../svg/new_game.svg"),
        _ if action.partial_eq(&Scoreboard) => include_bytes!("../../svg/scoreboard.svg"),
        _ if action.partial_eq(&Quit) => include_bytes!("../../svg/power.svg"),
        _ => return None,
    })
}

fn svg_icon(theme: Theme, bytes: &[u8]) -> Svg {
    svg()
        .data(bytes)
        .size(rems(1.0))
        .text_color(theme.text_color())
}
