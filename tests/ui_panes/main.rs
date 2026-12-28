//! The test binary `ui_panes`: one module for each former file `tests/<module>.rs`.

#[path = "../common/mod.rs"]
mod common;

mod active_panel;
mod agent_asks;
mod box_keys;
mod driver_draw;
mod fonts_tip;
mod help_keys;
mod interactivity;
mod jumps;
mod key_change;
mod key_hints;
mod keymap_cli;
mod keymap_hints;
mod layout;
mod links;
mod lofi;
mod note_head;
mod pane_click;
mod pane_drag;
mod picker_routes;
mod responsiveness;
mod side_panels;
mod start;
mod tab_waits;
mod tips;
mod ui_flows;
mod upgrade_button;
mod view;
mod wakes;
mod wrapped_text;
