use super::*;

pub(super) const LEFT: f32 = 264.;
pub(super) const RIGHT: f32 = 306.;
pub(super) const TOP: f32 = 76.;
pub(super) const BOTTOM: f32 = 76.;

pub(super) fn viewport(window: &Window, scale: f32) -> Rect {
    Rect::from_corners(
        Vec2::new(LEFT * scale, TOP * scale),
        Vec2::new(
            window.width() - RIGHT * scale,
            window.height() - BOTTOM * scale,
        ),
    )
}

#[derive(Component)]
pub(super) enum Choice {
    Overlay(usize),
    Scenario(usize),
}
#[derive(Component)]
pub(super) struct PrimaryAction;
#[derive(Component, Clone, Copy)]
pub(super) enum UiPanel {
    Selected,
    Empty,
    Settings,
    Views,
    Scenarios,
}
#[derive(Component)]
pub(super) struct ReserveValue(usize);
#[derive(Component)]
pub(super) struct ReserveMeter(usize);
#[derive(Component)]
pub(super) struct SelectedReserve(usize);
#[derive(Component, Clone, Copy)]
pub(super) enum ScrollArea {
    Left,
    Right,
    PopupLeft,
    PopupRight,
}

fn box_style() -> (Node, BackgroundColor, BorderColor) {
    (
        Node {
            padding: UiRect::all(px(12)),
            flex_shrink: 0.,
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(12)),
            flex_direction: FlexDirection::Column,
            row_gap: px(8),
            ..default()
        },
        BackgroundColor(SURFACE),
        BorderColor::all(BORDER),
    )
}

fn section(
    parent: &mut ChildSpawnerCommands,
    title: &str,
    children: impl FnOnce(&mut ChildSpawnerCommands),
) {
    parent.spawn(box_style()).with_children(|p| {
        label(p, title, 14., MUTED, None);
        children(p);
    });
}

fn action(
    parent: &mut ChildSpawnerCommands,
    title: &str,
    control: Control,
    field: Option<Field>,
    wide: bool,
    primary: bool,
) {
    let mut entity = parent.spawn((
        Button,
        Hovered::default(),
        control,
        Node {
            width: if wide { percent(100) } else { Val::Auto },
            min_height: px(36),
            padding: UiRect::axes(px(12), px(7)),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(8)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        BackgroundColor(if primary {
            Color::srgb(0.10, 0.29, 0.28)
        } else {
            SURFACE
        }),
        BorderColor::all(if primary { TEAL } else { BORDER }),
    ));
    if primary {
        entity.insert(PrimaryAction);
    }
    entity.with_children(|p| label(p, title, 16., if primary { TEAL } else { INK }, field));
}

fn panel(top: f32, bottom: f32, width: f32, left: bool) -> Node {
    Node {
        position_type: PositionType::Absolute,
        top: px(top),
        bottom: px(bottom),
        left: if left { px(0) } else { Val::Auto },
        right: if left { Val::Auto } else { px(0) },
        width: px(width),
        padding: UiRect::all(px(14)),
        flex_direction: FlexDirection::Column,
        row_gap: px(10),
        overflow: Overflow::scroll_y(),
        ..default()
    }
}

fn popup() -> (Node, BackgroundColor, BorderColor, ZIndex) {
    (
        Node {
            position_type: PositionType::Absolute,
            top: px(TOP + 12.),
            width: px(340),
            max_height: percent(85),
            overflow: Overflow::scroll_y(),
            padding: UiRect::all(px(18)),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(14)),
            flex_direction: FlexDirection::Column,
            row_gap: px(9),
            display: Display::None,
            ..default()
        },
        BackgroundColor(PANEL),
        BorderColor::all(BORDER),
        ZIndex(20),
    )
}

pub(super) fn setup_ui(commands: &mut Commands) {
    // Header
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: px(0),
                left: px(0),
                right: px(0),
                height: px(TOP),
                padding: UiRect::axes(px(20), px(10)),
                align_items: AlignItems::Center,
                column_gap: px(14),
                border: UiRect::bottom(px(1)),
                ..default()
            },
            BackgroundColor(PANEL),
            BorderColor::all(BORDER),
        ))
        .with_children(|p| {
            p.spawn((
                Node {
                    width: px(42),
                    height: px(42),
                    border_radius: BorderRadius::all(px(12)),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                BackgroundColor(SURFACE),
            ))
            .with_children(|p| {
                // Linked nodes form the observatory mark.
                p.spawn(BackgroundColor(TEAL)).insert(Node {
                    width: px(10),
                    height: px(10),
                    border_radius: BorderRadius::MAX,
                    ..default()
                });
                p.spawn(BackgroundColor(AMBER)).insert(Node {
                    width: px(10),
                    height: px(10),
                    border_radius: BorderRadius::MAX,
                    ..default()
                });
            });
            p.spawn(Node {
                flex_direction: FlexDirection::Column,
                row_gap: px(1),
                ..default()
            })
            .with_children(|p| {
                label(p, "Mycelium Treaty", 24., INK, Some(Field::Header));
                label(p, "ECOLOGICAL OBSERVATORY", 13., TEAL, None);
            });
            p.spawn(Node {
                flex_grow: 1.,
                ..default()
            });
            label(p, "", 16., MUTED, Some(Field::Clock));
            p.spawn((
                Node {
                    padding: UiRect::axes(px(10), px(6)),
                    border_radius: BorderRadius::MAX,
                    ..default()
                },
                BackgroundColor(SURFACE),
            ))
            .with_children(|p| label(p, "", 16., TEAL, Some(Field::RunState)));
            action(p, "Analytics", Control::Analytics, None, false, false);
            action(p, "Settings", Control::Settings, None, false, false);
        });

    // Left navigation and ecosystem summary
    commands
        .spawn((
            panel(TOP, BOTTOM, LEFT, true),
            ScrollArea::Left,
            ScrollPosition::default(),
            BackgroundColor(PANEL),
            BorderColor::all(BORDER),
        ))
        .with_children(|p| {
            section(p, "ECOSYSTEM HEALTH", |p| {
                label(p, "", 28., TEAL, Some(Field::Health));
                label(p, "", 16., INK, Some(Field::Overview));
                p.spawn(Node {
                    width: percent(100),
                    height: px(28),
                    align_items: AlignItems::End,
                    column_gap: px(2),
                    ..default()
                })
                .with_children(|p| {
                    for i in 0..16 {
                        p.spawn((
                            HistoryBar(i),
                            Node {
                                flex_grow: 1.,
                                height: percent(0),
                                border_radius: BorderRadius::all(px(2)),
                                ..default()
                            },
                            BackgroundColor(TEAL),
                        ));
                    }
                });
            });
            section(p, "MAP VIEW", |p| {
                label(p, "", 20., INK, Some(Field::Mode));
                label(p, "", 14., MUTED, Some(Field::ViewCount));
                action(p, "Browse views", Control::Views, None, true, false);
            });
            section(p, "NUTRIENT RESERVES", |p| {
                for (i, name) in NAMES.iter().enumerate() {
                    p.spawn(Node {
                        width: percent(100),
                        justify_content: JustifyContent::SpaceBetween,
                        ..default()
                    })
                    .with_children(|p| {
                        label(p, name, 15., INK, None);
                        p.spawn((
                            Text::new(""),
                            TextFont {
                                font_size: FontSize::Px(15.),
                                ..default()
                            },
                            TextColor(MUTED),
                            ReserveValue(i),
                        ));
                    });
                    p.spawn((
                        Node {
                            width: percent(100),
                            height: px(5),
                            border_radius: BorderRadius::MAX,
                            ..default()
                        },
                        BackgroundColor(BG),
                    ))
                    .with_children(|p| {
                        p.spawn((
                            ReserveMeter(i),
                            Node {
                                width: percent(0),
                                height: percent(100),
                                border_radius: BorderRadius::MAX,
                                ..default()
                            },
                            BackgroundColor([AMBER, TEAL, VIOLET, Color::srgb(0.35, 0.68, 1.)][i]),
                        ));
                    });
                }
            });
            section(p, "SCENARIO", |p| {
                label(p, "", 16., INK, Some(Field::Scenarios));
                action(p, "Choose scenario", Control::Scenario, None, true, false);
            });
        });

    // Inspector changes from a guide to contextual controls when a node is selected.
    commands
        .spawn((
            panel(TOP, BOTTOM, RIGHT, false),
            ScrollArea::Right,
            ScrollPosition::default(),
            BackgroundColor(PANEL),
            BorderColor::all(BORDER),
        ))
        .with_children(|p| {
            label(p, "INSPECTOR", 15., TEAL, None);
            p.spawn((UiPanel::Empty, box_style())).with_children(|p| {
                label(p, "Select an organism", 22., INK, None);
                label(
                    p,
                    "Click a node in the network to inspect its health, reserves and transfers.",
                    16.,
                    MUTED,
                    None,
                );
                label(p, "01  Select a node", 16., TEAL, None);
                label(p, "02  Review its condition", 16., INK, None);
                label(p, "03  Apply an intervention", 16., INK, None);
            });
            p.spawn((
                UiPanel::Selected,
                Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: px(8),
                    ..default()
                },
            ))
            .with_children(|p| {
                p.spawn(box_style()).with_children(|p| {
                    label(p, "ORGANISM DETAILS", 14., MUTED, None);
                    label(p, "", 20., INK, Some(Field::Inspector));
                    label(p, "HEALTH", 14., MUTED, None);
                    label(p, "", 24., TEAL, Some(Field::InspectorHealth));
                    label(p, "", 15., INK, Some(Field::InspectorStatus));
                    label(p, "", 15., MUTED, Some(Field::InspectorNetwork));
                    for (i, name) in NAMES.iter().enumerate() {
                        p.spawn(Node {
                            width: percent(100),
                            justify_content: JustifyContent::SpaceBetween,
                            ..default()
                        })
                        .with_children(|p| {
                            label(p, name, 15., INK, None);
                            p.spawn((
                                Text::new(""),
                                TextFont {
                                    font_size: FontSize::Px(15.),
                                    ..default()
                                },
                                TextColor(MUTED),
                                SelectedReserve(i),
                            ));
                        });
                    }
                    label(p, "", 14., MUTED, Some(Field::InspectorTransfer));
                });
                p.spawn(Node {
                    flex_direction: FlexDirection::Row,
                    column_gap: px(8),
                    ..default()
                })
                .with_children(|p| {
                    action(p, "Center", Control::Center, None, false, false);
                    action(p, "Clear", Control::ClearSelection, None, false, false);
                });
                section(p, "INTERVENTIONS", |p| {
                    label(p, "", 14., MUTED, Some(Field::LinkHint));
                    action(
                        p,
                        "Quarantine region",
                        Control::Quarantine,
                        None,
                        true,
                        true,
                    );
                    action(p, "Reopen region", Control::Reopen, None, true, false);
                    action(p, "Support reserves", Control::Support, None, true, false);
                    action(p, "Connect selection", Control::Connect, None, true, false);
                    action(
                        p,
                        "Disconnect selection",
                        Control::Disconnect,
                        None,
                        true,
                        false,
                    );
                });
            });
            section(p, "RECENT ACTIVITY", |p| {
                label(p, "", 15., MUTED, Some(Field::Activity));
            });
        });

    // Map legend, diagnostics and year progress
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: px(TOP + 14.),
                left: px(LEFT + 16.),
                padding: UiRect::axes(px(10), px(6)),
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BackgroundColor(PANEL),
        ))
        .with_children(|p| label(p, "", 14., MUTED, Some(Field::Legend)));
    commands.spawn((
        Text::new(""),
        TextFont {
            font_size: FontSize::Px(16.),
            ..default()
        },
        TextColor(INK),
        Node {
            position_type: PositionType::Absolute,
            bottom: px(BOTTOM + 18.),
            left: px(LEFT + 16.),
            ..default()
        },
        Field::Diagnostics,
    ));
    commands
        .spawn((
            Timeline,
            Node {
                position_type: PositionType::Absolute,
                left: px(LEFT),
                right: px(RIGHT),
                bottom: px(BOTTOM),
                height: px(4),
                ..default()
            },
            BackgroundColor(BORDER),
        ))
        .with_children(|p| {
            p.spawn((
                TimelineFill,
                Node {
                    width: percent(0),
                    height: percent(100),
                    ..default()
                },
                BackgroundColor(TEAL),
            ));
            for i in 0..8 {
                p.spawn((
                    TimelineMarker(i),
                    Node {
                        position_type: PositionType::Absolute,
                        width: px(3),
                        height: percent(100),
                        ..default()
                    },
                    BackgroundColor(AMBER),
                ));
            }
        });

    // Viewport navigation stays close to the map.
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                bottom: px(BOTTOM + 14.),
                right: px(RIGHT + 16.),
                align_items: AlignItems::Center,
                column_gap: px(10.),
                ..default()
            },
            ZIndex(2),
        ))
        .with_children(|p| {
            label(p, "Scroll to zoom · Arrows to pan", 14., MUTED, None);
            action(p, "Reset view", Control::ResetView, None, false, false);
        });

    // Playback dock
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                bottom: px(0),
                left: px(0),
                right: px(0),
                height: px(BOTTOM),
                padding: UiRect::axes(px(18), px(10)),
                align_items: AlignItems::Center,
                column_gap: px(8),
                border: UiRect::top(px(1)),
                ..default()
            },
            BackgroundColor(PANEL),
            BorderColor::all(BORDER),
        ))
        .with_children(|p| {
            label(p, "PLAYBACK", 14., MUTED, None);
            action(p, "", Control::Pause, Some(Field::PauseLabel), false, true);
            action(p, "Step", Control::Step, None, false, false);
            action(p, "", Control::Speed, Some(Field::SpeedLabel), false, false);
            p.spawn(Node {
                width: px(1),
                height: px(32),
                margin: UiRect::horizontal(px(4)),
                ..default()
            })
            .insert(BackgroundColor(BORDER));
            action(p, "Save", Control::Save, None, false, false);
            action(p, "Load", Control::Load, None, false, false);
            p.spawn(Node {
                flex_grow: 1.,
                ..default()
            });
            label(p, "", 15., MUTED, Some(Field::Footer));
        });

    commands
        .spawn((
            UiPanel::Settings,
            popup(),
            ScrollArea::PopupRight,
            ScrollPosition::default(),
        ))
        .with_children(|p| {
            label(p, "Display & session", 22., INK, None);
            label(p, "PREFERENCES", 14., MUTED, None);
            for (control, field) in [
                (Control::Motion, Field::MotionLabel),
                (Control::Particles, Field::ParticleLabel),
                (Control::Sound, Field::SoundLabel),
                (Control::Autosave, Field::AutosaveLabel),
                (Control::Slot, Field::SlotLabel),
                (Control::Interval, Field::IntervalLabel),
            ] {
                action(p, "", control, Some(field), true, false);
            }
            label(p, "TIMELINE", 14., MUTED, None);
            action(p, "Rewind 100 ticks", Control::Rewind, None, true, false);
            action(p, "Replay 100 ticks", Control::Forward, None, true, false);
            action(p, "Close settings", Control::Settings, None, true, false);
        });
    commands
        .spawn((
            UiPanel::Views,
            popup(),
            ScrollArea::PopupLeft,
            ScrollPosition::default(),
        ))
        .with_children(|p| {
            label(p, "Choose a map view", 22., INK, None);
            label(
                p,
                "Select a layer, or use Up / Down to change views.",
                16.,
                MUTED,
                None,
            );
            for (i, name) in OVERLAYS.iter().enumerate() {
                p.spawn((
                    Button,
                    Hovered::default(),
                    Choice::Overlay(i),
                    Node {
                        min_height: px(32),
                        width: percent(100),
                        padding: UiRect::horizontal(px(10)),
                        align_items: AlignItems::Center,
                        border_radius: BorderRadius::all(px(7)),
                        ..default()
                    },
                    BackgroundColor(SURFACE),
                ))
                .with_children(|p| label(p, name, 16., INK, None));
            }
            action(p, "Close views", Control::Views, None, true, false);
        });
    commands
        .spawn((
            UiPanel::Scenarios,
            popup(),
            ScrollArea::PopupLeft,
            ScrollPosition::default(),
        ))
        .with_children(|p| {
            label(p, "Choose a scenario", 22., INK, None);
            label(
                p,
                "Preview a scenario before starting a new simulation.",
                16.,
                MUTED,
                None,
            );
            for (i, scenario) in Scenario::ALL.iter().enumerate() {
                p.spawn((
                    Button,
                    Hovered::default(),
                    Choice::Scenario(i),
                    Node {
                        min_height: px(32),
                        width: percent(100),
                        padding: UiRect::horizontal(px(10)),
                        align_items: AlignItems::Center,
                        border_radius: BorderRadius::all(px(7)),
                        ..default()
                    },
                    BackgroundColor(SURFACE),
                ))
                .with_children(|p| label(p, scenario.name(), 16., INK, None));
            }
            label(p, "", 16., TEAL, Some(Field::ScenarioPreview));
            label(
                p,
                "Starting replaces the current simulation. Save first to keep it.",
                15.,
                MUTED,
                None,
            );
            action(
                p,
                "Start selected scenario",
                Control::StartScenario,
                None,
                true,
                true,
            );
            action(p, "Cancel", Control::Scenario, None, true, false);
        });
    commands
        .spawn((
            AnalyticsPanel,
            Node {
                position_type: PositionType::Absolute,
                left: percent(26),
                right: percent(26),
                top: percent(15),
                padding: UiRect::all(px(22)),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(16)),
                flex_direction: FlexDirection::Column,
                row_gap: px(12),
                display: Display::None,
                ..default()
            },
            BackgroundColor(PANEL),
            BorderColor::all(BORDER),
            ZIndex(20),
        ))
        .with_children(|p| {
            label(p, "Ecosystem analytics", 24., INK, None);
            label(p, "", 16., INK, Some(Field::Analytics));
            p.spawn(Node {
                width: percent(100),
                height: px(110),
                align_items: AlignItems::End,
                column_gap: px(3),
                ..default()
            })
            .with_children(|p| {
                for i in 0..32 {
                    p.spawn((
                        AnalyticsBar(i),
                        Node {
                            flex_grow: 1.,
                            height: percent(1),
                            ..default()
                        },
                        BackgroundColor(TEAL),
                    ));
                }
            });
            action(p, "Next chart", Control::AnalyticsNext, None, true, true);
            action(p, "Close analytics", Control::Analytics, None, true, false);
        });
}

pub(super) fn update_visibility(s: Res<Session>, mut panels: Query<(&UiPanel, &mut Node)>) {
    for (panel, mut node) in &mut panels {
        let visible = match panel {
            UiPanel::Selected => s.selected.is_some(),
            UiPanel::Empty => s.selected.is_none(),
            UiPanel::Settings => s.settings,
            UiPanel::Views => s.views,
            UiPanel::Scenarios => s.scenario_menu,
        };
        node.display = if visible {
            Display::Flex
        } else {
            Display::None
        };
        match panel {
            UiPanel::Settings => {
                node.right = px(16);
                node.left = Val::Auto;
            }
            UiPanel::Views | UiPanel::Scenarios => {
                node.left = px(LEFT + 12.);
            }
            _ => {}
        }
    }
}

pub(super) fn update_meters(
    s: Res<Session>,
    snapshot: Res<RenderSnapshot>,
    mut values: Query<(&ReserveValue, &mut Text)>,
    mut meters: Query<(&ReserveMeter, &mut Node)>,
    mut selected: Query<(&SelectedReserve, &mut Text), Without<ReserveValue>>,
) {
    let state = s.sim.state();
    if let Some(organism) = snapshot.data.iter().find(|o| Some(o.id) == s.selected) {
        for (index, mut text) in &mut selected {
            text.0 = format!(
                "{} / {}",
                organism.stock[index.0],
                mycelium_simulation::capacity(organism.kind)[index.0]
            );
        }
    }
    for (index, mut text) in &mut values {
        text.0 = format!("{:.1}k", state.metrics.reserves[index.0] as f64 / 1000.);
    }
    for (index, mut node) in &mut meters {
        let initial = state.ledger.initial[index.0].max(1);
        let fraction = state.metrics.reserves[index.0] as f32 / initial as f32;
        node.width = percent((fraction * 100.).clamp(0., 100.));
    }
}

pub(super) fn scroll_panels(
    windows: Query<&Window>,
    scale: Res<bevy::ui::UiScale>,
    mut wheel: MessageReader<bevy::input::mouse::MouseWheel>,
    mut panels: Query<(&ScrollArea, &ComputedNode, &mut ScrollPosition, &Node)>,
) {
    let events: Vec<_> = wheel.read().map(|event| event.y).collect();
    let Ok(window) = windows.single() else { return };
    let Some(cursor) = window.cursor_position() else {
        return;
    };
    for (area, computed, mut position, node) in &mut panels {
        if node.display == Display::None {
            continue;
        }
        let size = computed.size() * computed.inverse_scale_factor() * scale.0;
        let scale = scale.0;
        let inside = match area {
            ScrollArea::Left => {
                cursor.x < LEFT * scale
                    && cursor.y > TOP * scale
                    && cursor.y < window.height() - BOTTOM * scale
            }
            ScrollArea::Right => {
                cursor.x > window.width() - RIGHT * scale
                    && cursor.y > TOP * scale
                    && cursor.y < window.height() - BOTTOM * scale
            }
            ScrollArea::PopupLeft => {
                cursor.x >= (LEFT + 12.) * scale
                    && cursor.x <= (LEFT + 12.) * scale + size.x
                    && cursor.y >= (TOP + 12.) * scale
                    && cursor.y <= (TOP + 12.) * scale + size.y
            }
            ScrollArea::PopupRight => {
                cursor.x >= window.width() - 16. * scale - size.x
                    && cursor.x <= window.width() - 16. * scale
                    && cursor.y >= (TOP + 12.) * scale
                    && cursor.y <= (TOP + 12.) * scale + size.y
            }
        };
        if inside {
            let max = ((computed.content_size() - computed.size())
                * computed.inverse_scale_factor())
            .y
            .max(0.);
            let delta: f32 = events.iter().sum();
            position.0.y = (position.0.y - delta * 32.).clamp(0., max);
        }
    }
}
