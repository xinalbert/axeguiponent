use axeguiponent::{
    CommandPalette, CommandPaletteEvent, CommandPaletteState, PaletteItem, StatusBar, StatusItem,
    TabBar, TabBarEvent, TabItem,
};
use egui::{Context, Event, Id, Key, Modifiers, PointerButton, Pos2, RawInput, Rect, pos2, vec2};

fn input(events: Vec<Event>) -> RawInput {
    RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(800.0, 500.0))),
        events,
        ..Default::default()
    }
}

fn run_frame(ctx: &Context, events: Vec<Event>, ui: impl FnMut(&mut egui::Ui)) {
    ctx.run_ui(input(events), ui).drop_without_applying_deltas();
}

fn key(key: Key) -> Event {
    Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    }
}

fn pointer(pos: Pos2, pressed: bool) -> Vec<Event> {
    vec![
        Event::PointerMoved(pos),
        Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        },
    ]
}

#[test]
fn closing_an_inactive_tab_reports_its_stable_id() {
    let ctx = Context::default();
    let id = Id::unique("tabs");
    let tabs = [
        TabItem {
            id: 10,
            label: "First",
            dirty: false,
        },
        TabItem {
            id: 20,
            label: "Second",
            dirty: true,
        },
    ];
    let mut event = None;
    let mut frame = |events| {
        run_frame(&ctx, events, |ui| {
            event = TabBar::new(id).show(ui, &tabs, Some(10)).or(event);
        });
        let close_id = id.with(("tab", 20_i32)).with("close");
        ctx.read_response(close_id)
            .expect("close button")
            .rect
            .center()
    };
    let close = frame(vec![]);
    frame(pointer(close, true));
    frame(pointer(close, false));
    assert_eq!(event, Some(TabBarEvent::Close(20)));
}

fn run_palettes(
    ctx: &Context,
    events: Vec<Event>,
    first_state: &mut CommandPaletteState,
    second_state: &mut CommandPaletteState,
) -> (
    Option<CommandPaletteEvent<usize>>,
    Option<CommandPaletteEvent<usize>>,
) {
    let mut actions = (None, None);
    run_frame(ctx, events, |_| {
        let first = CommandPalette::new(Id::unique("first_palette"));
        let second = CommandPalette::new(Id::unique("second_palette")).top_offset(270.0);
        actions.0 = first
            .show(ctx, first_state, |query| {
                ["Open", "Save"]
                    .into_iter()
                    .enumerate()
                    .filter(|(_, label)| label.contains(query))
                    .map(|(id, label)| PaletteItem {
                        id,
                        label,
                        detail: "",
                    })
                    .collect()
            })
            .inner
            .or(actions.0);
        actions.1 = second
            .show(ctx, second_state, |_| {
                vec![PaletteItem {
                    id: 42,
                    label: "Second palette",
                    detail: "",
                }]
            })
            .inner
            .or(actions.1);
    });
    actions
}

#[test]
fn palette_uses_fresh_results_and_only_the_focused_instance_submits() {
    let ctx = Context::default();
    let mut first = CommandPaletteState::default();
    let mut second = CommandPaletteState::default();
    first.request_focus();
    run_palettes(&ctx, vec![], &mut first, &mut second);
    let actions = run_palettes(
        &ctx,
        vec![Event::Text("Sav".into()), key(Key::Enter)],
        &mut first,
        &mut second,
    );
    assert_eq!(first.query(), "Sav");
    assert_eq!(second.query(), "");
    assert_eq!(actions, (Some(CommandPaletteEvent::Submit(Some(1))), None));
}

#[test]
fn palette_pages_keeps_the_selected_id_after_reordering_and_dismisses() {
    let ctx = Context::default();
    let mut state = CommandPaletteState::default();
    let id = Id::unique("page_palette");
    state.request_focus();
    let mut frame = |events, reordered| {
        let mut action = None;
        run_frame(&ctx, events, |_| {
            action = CommandPalette::new(id)
                .visible_rows(4)
                .show(&ctx, &mut state, |_| {
                    (0..30)
                        .map(|position| PaletteItem {
                            id: if reordered {
                                (position + 1) % 30
                            } else {
                                position
                            },
                            label: "Result",
                            detail: "",
                        })
                        .collect()
                })
                .inner
                .or(action);
        });
        action
    };
    assert_eq!(frame(vec![], false), None);
    assert_eq!(
        frame(vec![key(Key::PageDown), key(Key::ArrowDown)], false),
        None
    );
    assert_eq!(
        frame(vec![key(Key::Enter)], true),
        Some(CommandPaletteEvent::Submit(Some(5)))
    );
    assert_eq!(
        frame(vec![key(Key::Escape)], true),
        Some(CommandPaletteEvent::Dismiss)
    );
}

#[test]
fn status_bar_only_emits_actions_for_clickable_items() {
    let ctx = Context::default();
    let id = Id::unique("status");
    let mut action = None;
    let mut frame = |events| {
        run_frame(&ctx, events, |ui| {
            action = StatusBar::new(id)
                .show(
                    ui,
                    &[StatusItem::text("Ready")],
                    &[StatusItem::button("Go to line", 28)],
                )
                .or(action);
        });
        action
    };
    assert_eq!(frame(vec![]), None);
    assert_eq!(frame(pointer(pos2(18.0, 15.0), true)), None);
    assert_eq!(frame(pointer(pos2(18.0, 15.0), false)), None);
    assert_eq!(frame(pointer(pos2(770.0, 15.0), true)), None);
    assert_eq!(frame(pointer(pos2(770.0, 15.0), false)), Some(28));
}
