//! Sync page shell (MOBILE_PLAN.md §7.1). Buttons only write `SyncRequest`; the sync client
//! (milestone N4) does the work. State shown here comes from `SyncStatus` and `SyncLink`.
//!
//! Code entry is an on-screen Crockford base32 keypad: Bevy has a `TextInput` widget, but a
//! keypad needs no soft keyboard and works the same on desktop and phones.
use super::phone::status_color;
use super::side_panel::header;
use super::theme::*;
use super::widgets::*;
use crate::sync::{SyncLink, SyncRequest, SyncStatus};
use bevy::picking::Pickable;
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, observe};

/// Crockford base32 alphabet (no I, L, O, U).
pub const CROCKFORD: &str = "0123456789ABCDEFGHJKMNPQRSTVWXYZ";
/// Characters in a sync code, excluding the `PT-` prefix and dashes (80 bits = 16 symbols).
pub const CODE_LEN: usize = 16;

/// Characters typed so far on the keypad.
#[derive(Resource, Default, Debug)]
pub struct LinkEntry(pub String);

#[derive(Component)]
pub struct SyncStatusText;
#[derive(Component)]
pub struct SyncStatusDot;
#[derive(Component)]
pub struct SyncDetailText;
/// Shown only while no sync code exists (sync off).
#[derive(Component)]
pub struct EnableBlock;
/// Shown only once a sync code exists.
#[derive(Component)]
pub struct CodeBlock;
#[derive(Component)]
pub struct SyncCodeText;
#[derive(Component)]
pub struct LinkEntryText;
#[derive(Component)]
pub struct LinkSubmit;

/// `PT-AB12-____-____-____` view of the typed characters.
pub fn format_entry(entry: &str) -> String {
    let mut out = String::from("PT");
    let mut chars = entry.chars();
    for i in 0..CODE_LEN {
        if i % 4 == 0 {
            out.push('-');
        }
        out.push(chars.next().unwrap_or('_'));
    }
    out
}

/// Final code string sent in `SyncRequest::Link` (`PT-XXXX-XXXX-XXXX-XXXX`), if complete.
pub fn complete_code(entry: &str) -> Option<String> {
    if entry.chars().count() != CODE_LEN {
        return None;
    }
    Some(format_entry(entry))
}

/// Status headline for a [`SyncStatus`].
pub fn status_line(s: SyncStatus) -> &'static str {
    match s {
        SyncStatus::Off => "Cloud sync is off",
        SyncStatus::Idle => "Cloud sync is on",
        SyncStatus::Pulling => "Checking the cloud...",
        SyncStatus::Pushing => "Saving to the cloud...",
        SyncStatus::Offline => "Offline. Will retry",
        SyncStatus::Error => "Sync problem. Try again",
    }
}

fn section_label(p: &mut ChildSpawnerCommands, fonts: &Fonts, text: &str) {
    p.spawn((
        Node {
            margin: UiRect::top(px(SP_2)),
            ..default()
        },
        label(text, fonts.bold(FS_LABEL), TEXT_LO),
    ));
}

fn wide_button(style: ButtonStyle, on: impl Bundle) -> impl Bundle {
    (
        button(
            style,
            Node {
                width: percent(100),
                height: px(48),
                ..default()
            },
        ),
        on,
    )
}

/// Contents of the Sync tab page (the scroll container is created by the side panel).
pub fn spawn_sync_page(p: &mut ChildSpawnerCommands, fonts: &Fonts) {
    header(p, fonts, "CLOUD SYNC", spacer());

    // Status card.
    p.spawn(panel(
        1,
        Node {
            flex_shrink: 0.0,
            padding: UiRect::all(px(SP_3)),
            ..column(SP_1)
        },
    ))
    .with_children(|p| {
        p.spawn((row(SP_2), Pickable::IGNORE)).with_children(|p| {
            p.spawn((
                SyncStatusDot,
                Node {
                    width: px(10),
                    height: px(10),
                    border_radius: BorderRadius::MAX,
                    ..default()
                },
                BackgroundColor(TEXT_LO),
                Pickable::IGNORE,
            ));
            p.spawn((
                label("Cloud sync is off", fonts.bold(FS_TITLE), TEXT_HI),
                SyncStatusText,
            ));
        });
        p.spawn((
            para(
                "Back up your progress and keep playing on another device.",
                fonts.semi(FS_LABEL),
                TEXT_MID,
            ),
            SyncDetailText,
        ));
    });

    // Turn on (sync off).
    p.spawn((
        EnableBlock,
        Node {
            flex_shrink: 0.0,
            ..column(SP_2)
        },
    ))
    .with_children(|p| {
        p.spawn(wide_button(
            ButtonStyle::Primary,
            observe(|_: On<Activate>, mut w: MessageWriter<SyncRequest>| {
                w.write(SyncRequest::Enable);
            }),
        ))
        .with_children(|p| {
            p.spawn(ink(
                "TURN ON CLOUD SYNC",
                fonts.bold(FS_BODY + 1.0),
                Ink::Label,
            ));
        });
    });

    // Sync code (sync on).
    p.spawn((
        CodeBlock,
        Node {
            display: Display::None,
            flex_shrink: 0.0,
            ..column(SP_1)
        },
    ))
    .with_children(|p| {
        section_label(p, fonts, "YOUR SYNC CODE");
        p.spawn((
            Node {
                padding: UiRect::axes(px(SP_3), px(SP_3)),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(R_BUTTON)),
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(WELL),
            BorderColor::all(ELECTRIC.with_alpha(0.5)),
            Pickable::IGNORE,
        ))
        .with_children(|p| {
            p.spawn((
                label("PT-____-____-____-____", fonts.mono(FS_TITLE), ELECTRIC),
                SyncCodeText,
            ));
        });
        p.spawn(para(
            "Enter this code on your other device to link it.",
            fonts.semi(FS_LABEL),
            TEXT_LO,
        ));
    });

    // Link this device.
    section_label(p, fonts, "LINK THIS DEVICE");
    p.spawn((
        Node {
            padding: UiRect::axes(px(SP_3), px(SP_3)),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(R_BUTTON)),
            justify_content: JustifyContent::Center,
            flex_shrink: 0.0,
            ..default()
        },
        BackgroundColor(WELL),
        BorderColor::all(LINE),
        Pickable::IGNORE,
    ))
    .with_children(|p| {
        p.spawn((
            label(format_entry(""), fonts.mono(FS_TITLE), TEXT_HI),
            LinkEntryText,
        ));
    });
    // Keypad: 6 columns of >= 44 px keys.
    p.spawn(Node {
        display: Display::Grid,
        width: percent(100),
        flex_shrink: 0.0,
        grid_template_columns: vec![RepeatedGridTrack::flex(6, 1.0)],
        grid_auto_rows: vec![GridTrack::px(46.0)],
        row_gap: px(6),
        column_gap: px(6),
        ..default()
    })
    .with_children(|p| {
        for ch in CROCKFORD.chars() {
            p.spawn((
                button(ButtonStyle::Ghost, Node::default()),
                observe(move |_: On<Activate>, mut e: ResMut<LinkEntry>| {
                    if e.0.chars().count() < CODE_LEN {
                        e.0.push(ch);
                    }
                }),
            ))
            .with_children(|p| {
                p.spawn(ink(ch.to_string(), fonts.bold(FS_TITLE), Ink::Label));
            });
        }
        p.spawn((
            button(ButtonStyle::Ghost, Node::default()),
            observe(|_: On<Activate>, mut e: ResMut<LinkEntry>| {
                e.0.pop();
            }),
        ))
        .with_children(|p| {
            p.spawn(ink("DEL", fonts.bold(FS_LABEL), Ink::Label));
        });
        p.spawn((
            button(ButtonStyle::Ghost, Node::default()),
            observe(|_: On<Activate>, mut e: ResMut<LinkEntry>| {
                e.0.clear();
            }),
        ))
        .with_children(|p| {
            p.spawn(ink("CLR", fonts.bold(FS_LABEL), Ink::Label));
        });
    });
    p.spawn((
        LinkSubmit,
        wide_button(
            ButtonStyle::Buy,
            observe(
                |_: On<Activate>, e: Res<LinkEntry>, mut w: MessageWriter<SyncRequest>| {
                    if let Some(code) = complete_code(&e.0) {
                        w.write(SyncRequest::Link(code));
                    }
                },
            ),
        ),
    ))
    .with_children(|p| {
        p.spawn(ink(
            "LINK THIS DEVICE",
            fonts.bold(FS_BODY + 1.0),
            Ink::Label,
        ));
    });

    // Sync now.
    section_label(p, fonts, "SYNC");
    p.spawn(wide_button(
        ButtonStyle::Ghost,
        observe(|_: On<Activate>, mut w: MessageWriter<SyncRequest>| {
            w.write(SyncRequest::Pull);
        }),
    ))
    .with_children(|p| {
        p.spawn(ink("SYNC NOW", fonts.bold(FS_BODY + 1.0), Ink::Label));
    });
    // Bottom breathing room above the tab bar.
    p.spawn(Node {
        height: px(SP_5),
        flex_shrink: 0.0,
        ..default()
    });
}

/// Status line, code, entry well and button states.
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub fn sync_settings(
    status: Option<Res<SyncStatus>>,
    link: Option<Res<SyncLink>>,
    entry: Res<LinkEntry>,
    mut texts: ParamSet<(
        Query<&mut Text, With<SyncStatusText>>,
        Query<&mut Text, With<SyncCodeText>>,
        Query<&mut Text, With<LinkEntryText>>,
        Query<&mut Text, With<SyncDetailText>>,
    )>,
    mut dots: Query<&mut BackgroundColor, With<SyncStatusDot>>,
    mut enable: Query<&mut Node, (With<EnableBlock>, Without<CodeBlock>)>,
    mut code: Query<&mut Node, (With<CodeBlock>, Without<EnableBlock>)>,
    mut submit: Query<&mut ButtonState, With<LinkSubmit>>,
) {
    let st = status.map_or(SyncStatus::Off, |s| *s);
    let code_str = link.as_ref().and_then(|l| l.sync_code.clone());
    let dirty = link.as_ref().is_some_and(|l| l.dirty);
    for mut t in &mut texts.p0() {
        set_text(&mut t, status_line(st));
    }
    for mut t in &mut texts.p1() {
        set_text(
            &mut t,
            code_str.as_deref().unwrap_or("PT-____-____-____-____"),
        );
    }
    for mut t in &mut texts.p2() {
        set_text(&mut t, &format_entry(&entry.0));
    }
    let detail = match st {
        SyncStatus::Off => "Back up your progress and keep playing on another device.",
        SyncStatus::Idle if dirty => "Local changes will upload shortly.",
        SyncStatus::Idle => "Everything is backed up.",
        SyncStatus::Pulling | SyncStatus::Pushing => "Hang on a moment.",
        SyncStatus::Offline => "Your progress is safe on this device.",
        SyncStatus::Error => "Your progress is safe on this device.",
    };
    for mut t in &mut texts.p3() {
        set_text(&mut t, detail);
    }
    for mut d in &mut dots {
        set_bg(&mut d, status_color(st));
    }
    let has_code = code_str.is_some();
    for mut n in &mut enable {
        set_display(&mut n, !has_code && st == SyncStatus::Off);
    }
    for mut n in &mut code {
        set_display(&mut n, has_code);
    }
    let ready = complete_code(&entry.0).is_some();
    for mut b in &mut submit {
        if b.enabled != ready {
            b.enabled = ready;
        }
    }
}

/// Keep the entry text from outliving a successful link (called when the code appears).
pub fn clear_entry_on_link(link: Option<Res<SyncLink>>, mut entry: ResMut<LinkEntry>) {
    if let Some(l) = link
        && l.is_changed()
        && l.sync_code.is_some()
        && !entry.0.is_empty()
    {
        entry.0.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crockford_has_32_unique_symbols_without_ambiguous_letters() {
        assert_eq!(CROCKFORD.chars().count(), 32);
        for c in ['I', 'L', 'O', 'U'] {
            assert!(!CROCKFORD.contains(c));
        }
    }

    #[test]
    fn entry_formats_as_grouped_code() {
        assert_eq!(format_entry(""), "PT-____-____-____-____");
        assert_eq!(format_entry("AB12C"), "PT-AB12-C___-____-____");
        assert_eq!(complete_code("AB12C"), None);
        assert_eq!(
            complete_code("0123456789ABCDEF").as_deref(),
            Some("PT-0123-4567-89AB-CDEF")
        );
    }

    #[test]
    fn status_lines() {
        assert_eq!(status_line(SyncStatus::Off), "Cloud sync is off");
        assert_ne!(
            status_line(SyncStatus::Error),
            status_line(SyncStatus::Idle)
        );
    }
}
