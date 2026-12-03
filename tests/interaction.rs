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

#[test]
fn fixed_tabs_can_be_selected_without_document_controls() {
    let ctx = Context::default();
    let id = Id::unique("fixed-tabs");
    let tabs = [TabItem {
        id: 20,
        label: "User Settings",
        dirty: true,
    }];
    let frame = |events| {
        let mut action = None;
        run_frame(&ctx, events, |ui| {
            action = TabBar::new(id)
                .without_document_controls()
                .show(ui, &tabs, Some(20))
                .or(action);
        });
        action
    };
    frame(vec![]);
    let tab_id = id.with(("tab", 20_i32));
    assert!(ctx.read_response(tab_id.with("close")).is_none());
    let rect = ctx.read_response(tab_id).unwrap().rect;
    let pos = pos2(rect.right() - 10.0, rect.center().y);
    frame(pointer(pos, true));
    assert_eq!(frame(pointer(pos, false)), Some(TabBarEvent::Select(20)));
}

#[test]
fn tab_drag_only_detaches_on_release_outside_the_bar() {
    let ctx = Context::default();
    let id = Id::unique("detach-tabs");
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
    let bounds = Rect::from_min_max(Pos2::ZERO, pos2(800.0, 55.0));
    let frame = |events| {
        let mut action = None;
        run_frame(&ctx, events, |ui| {
            action = TabBar::new(id)
                .detach_outside(bounds)
                .show(ui, &tabs, Some(10))
                .or(action);
        });
        action
    };
    frame(vec![]);
    let body = ctx
        .read_response(id.with(("tab", 20_i32)))
        .unwrap()
        .rect
        .center();
    let outside = body + vec2(0.0, 100.0);
    assert_eq!(frame(pointer(body, true)), None);
    assert_eq!(frame(vec![Event::PointerMoved(outside)]), None);
    assert_eq!(
        frame(pointer(outside, false)),
        Some(TabBarEvent::Detach(20))
    );
    assert_eq!(frame(pointer(body, true)), None);
    assert_eq!(frame(vec![Event::PointerMoved(outside)]), None);
    assert_eq!(frame(pointer(body, false)), None);
    assert_eq!(frame(pointer(body, true)), None);
    assert_eq!(frame(pointer(body, false)), Some(TabBarEvent::Select(20)));
}

#[test]
fn flat_tabs_outline_selection_and_keyboard_focus() {
    use axeguiponent::TabBarStyle;
    use egui::{Color32, epaint::Shape};

    let ctx = Context::default();
    let id = Id::unique("flat-tabs");
    let selected_border = Color32::from_rgb(16, 108, 224);
    let focus_border = Color32::from_rgb(213, 121, 18);
    let tabs = [
        TabItem {
            id: 10,
            label: "First",
            dirty: false,
        },
        TabItem {
            id: 20,
            label: "Second",
            dirty: false,
        },
    ];
    let draw = |events| {
        let output = ctx.run_ui(input(events), |ui| {
            let mut style = TabBarStyle::from_ui(ui);
            style.border = selected_border;
            style.hover_border = focus_border;
            TabBar::new(id)
                .style(style)
                .flat()
                .show(ui, &tabs, Some(10));
        });
        let count_strokes = |color| {
            output
                .shapes
                .iter()
                .filter(|shape| matches!(&shape.shape, Shape::Rect(rect) if rect.stroke.color == color && rect.stroke.width > 0.0))
                .count()
        };
        let strokes = (count_strokes(selected_border), count_strokes(focus_border));
        output.drop_without_applying_deltas();
        strokes
    };
    assert_eq!(draw(vec![]), (1, 0));

    let inactive = id.with(("tab", 20_i32));
    let position = ctx.read_response(inactive).unwrap().rect.center();
    assert_eq!(draw(vec![Event::PointerMoved(position)]), (1, 0));

    ctx.memory_mut(|memory| memory.request_focus(inactive));
    assert_eq!(draw(vec![]), (1, 1));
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

#[cfg(feature = "table")]
#[test]
fn data_table_requests_visible_cells_and_skips_empty_rows() {
    use std::collections::HashSet;

    use axeguiponent::integrations::table::{
        DataTable, TableColumn,
        upstream::{Table, TableState},
    };

    let ctx = Context::default();
    let id = Id::unique("virtual_table");
    let mut cells = HashSet::new();
    for rows in [50_000, 0] {
        cells.clear();
        run_frame(&ctx, vec![], |ui| {
            let table_id = Table::new().id_salt(id).get_id(ui);
            DataTable::new(
                id,
                rows,
                [
                    TableColumn::new("ID", 100.0),
                    TableColumn::new("Name", 200.0),
                ],
            )
            .sticky_columns(1)
            .show(ui, |ui, info| {
                cells.insert((info.row_nr, info.col_nr));
                ui.add(egui::Label::new("Visible cell").truncate());
            });
            let layout = TableState::load(ui.ctx(), table_id).expect("table layout");
            assert_eq!(layout.col_widths[&Id::unique(0_usize)], 100.0);
            assert_eq!(layout.col_widths[&Id::unique(1_usize)], 200.0);
        });
        if rows > 0 {
            assert!(cells.contains(&(0, 0)));
            assert!(cells.contains(&(0, 1)));
            assert!(cells.iter().all(|(row, _)| *row < 50));
        } else {
            assert!(cells.is_empty());
        }
    }
}

#[cfg(feature = "tree")]
#[test]
fn file_tree_activates_the_selected_file_after_a_rename() {
    use axeguiponent::integrations::tree::{Action, FileNode, FileTree, TreeViewState};

    let ctx = Context::default();
    let id = Id::unique("files");
    let mut state = TreeViewState::default();
    state.set_one_selected(42);
    run_frame(&ctx, vec![], |ui| {
        let files = [FileNode::file(42, "original.rs")];
        let roots = [FileNode::directory(7, "src", &files).initially_open(true)];
        FileTree::new(id)
            .show(ui, &mut state, &roots)
            .response
            .request_focus();
    });

    let mut opened = Vec::new();
    run_frame(&ctx, vec![key(Key::Enter)], |ui| {
        let files = [
            FileNode::file(43, "another.rs"),
            FileNode::file(42, "renamed.rs"),
        ];
        // The state retains the user's choice after the initial render.
        state.set_openness(7, true);
        let roots = [FileNode::directory(7, "src", &files)];
        for action in FileTree::new(id).show(ui, &mut state, &roots).inner {
            if let Action::Activate(activation) = action {
                opened.extend(activation.selected);
            }
        }
    });
    assert_eq!(opened, [42]);
}

#[cfg(feature = "toast")]
#[test]
fn timed_notifications_expire_and_errors_remain_visible() {
    use axeguiponent::integrations::toast::{ToastKind, notification, notification_stack};
    use egui::Shape;

    fn text_position(shape: &Shape, value: &str) -> Option<Pos2> {
        match shape {
            Shape::Text(text) if text.galley.text() == value => {
                Some(text.visual_bounding_rect().center())
            }
            Shape::Vec(shapes) => shapes.iter().find_map(|shape| text_position(shape, value)),
            _ => None,
        }
    }

    let ctx = Context::default();
    let mut stack = notification_stack(Id::unique("test_notifications"));
    stack
        .add(notification(ToastKind::Info, "Information message"))
        .add(notification(ToastKind::Error, "Error message"));
    let mut render = |time, events| {
        let mut input = input(events);
        input.time = Some(time);
        let output = ctx.run_ui(input, |ui| stack.show(ui));
        let positions = ["Information message", "Error message", "Dismiss"].map(|value| {
            output
                .shapes
                .iter()
                .find_map(|shape| text_position(&shape.shape, value))
        });
        output.drop_without_applying_deltas();
        positions
    };
    // Allow the areas to finish measuring before checking the visible labels.
    render(0.0, vec![]);
    let [info, error, _] = render(0.2, vec![]);
    assert!(info.is_some() && error.is_some());

    render(5.0, vec![]);
    let [info, error, dismiss] = render(5.1, vec![]);
    assert!(info.is_none() && error.is_some());
    let dismiss = dismiss.expect("dismiss button for the remaining error");
    render(5.2, pointer(dismiss, true));
    render(5.3, pointer(dismiss, false));
    assert!(render(5.4, vec![])[1].is_none());
}
