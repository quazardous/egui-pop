//! A panel opened on the bus (ADR 0029): `pop.panel.open` is the one way
//! to open a panel, whoever asks: a menu, a tab bar's "+", a group's menu,
//! the `<panel>.toggle` command, an agent or a test.
//!
//! The ask names the panel and where it opens ([`OpenPlace`]):
//!
//! - `last`: where it was when it closed (its area among the same tabs, at
//!   its index; its window; its float). That place gone (the tabs it sat
//!   with are gone), it joins the current group, the focused panel's tabs,
//!   when its areas allow it there, else its declared area. A panel
//!   already open is shown where it is.
//! - `here`: in the tab group holding `group` (any panel of it, docked,
//!   floating or detached), else in the focused panel's; moved there when
//!   it is open elsewhere.
//! - an area (`start_side`, …): docked there.
//!
//! The workbench's listener ([`PANEL_OPEN`]) runs the `workbench.show`
//! step, so a plugin may veto it, and the layout's change is said as
//! `pop.layout.changed`. For a panel declared with several
//! (`PanelSpec::instances`), `instance` names which opens: `"new"` makes
//! the next instance (`<panel>#<n>`) and opens it at `place`, an
//! instance's id opens that one.

use bus_contract::{Bus, ListenOpts, Point, PointId, PointKind};
use egui_pop_model::ids::PanelId;
use egui_pop_model::panels::Area;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::{OWNER, asking};
use crate::steps::Outcome;
use crate::workbench::{Change, area_from, area_name};

/// Where a panel opens ([`PanelOpenAsk::place`]). Written `"last"`,
/// `"here"` or an area's name (`"start_side"`, `"end_side"`, `"bottom"`,
/// `"center"`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum OpenPlace {
    /// Where it was when it closed; that place gone, the current group
    /// when its areas allow it, else its declared area.
    #[default]
    Last,
    /// In the tab group holding [`PanelOpenAsk::group`], else the focused
    /// panel's.
    Here,
    /// Docked in an area.
    Area(Area),
}

impl OpenPlace {
    /// Its name in an ask or a step's arguments.
    pub fn as_str(self) -> &'static str {
        match self {
            OpenPlace::Last => "last",
            OpenPlace::Here => "here",
            OpenPlace::Area(a) => area_name(a),
        }
    }

    /// A place from its name.
    pub fn parse(name: &str) -> Option<OpenPlace> {
        match name {
            "last" => Some(OpenPlace::Last),
            "here" => Some(OpenPlace::Here),
            other => area_from(other).map(OpenPlace::Area),
        }
    }
}

impl Serialize for OpenPlace {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for OpenPlace {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let name = String::deserialize(d)?;
        OpenPlace::parse(&name).ok_or_else(|| {
            serde::de::Error::custom(format!(
                "no place `{name}` (`last`, `here` or an area's name)"
            ))
        })
    }
}

/// A panel asked open: which panel, where, and who asks.
///
/// ```
/// use egui_pop_api::bus::{OpenPlace, PanelOpenAsk};
///
/// let ask = PanelOpenAsk::new("app.outline", OpenPlace::Here, "app").group("app.inspector");
/// let json = serde_json::to_value(&ask).unwrap();
/// assert_eq!(json["place"], "here");
/// assert_eq!(json["group"], "app.inspector");
/// ```
///
/// Need (layout): open a closed panel again where it was, or in a given tab group.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PanelOpenAsk {
    /// The panel's id.
    pub panel: String,
    /// Where it opens; `last` when not given.
    #[serde(default)]
    pub place: OpenPlace,
    /// For [`OpenPlace::Here`]: a panel of the tab group it joins; the
    /// focused panel's group when not given.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
    /// For a panel declared with several: `"new"` opens a new instance,
    /// an instance's id (`<panel>#<n>`) that one; the panel itself when
    /// not given.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub instance: Option<String>,
    /// Who asks: a plugin's id, a menu's, an agent's.
    pub owner: String,
    /// The application window it is asked from, by id (`main` for the
    /// main window): where it opens when its last place is in no window
    /// shown (rule A). Menus, commands and keys fill it in with the
    /// window they run in when not given.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub origin: Option<String>,
}

impl PanelOpenAsk {
    pub fn new(panel: impl Into<String>, place: OpenPlace, owner: impl Into<String>) -> Self {
        Self {
            panel: panel.into(),
            place,
            group: None,
            instance: None,
            owner: owner.into(),
            origin: None,
        }
    }

    /// The window it is asked from, by id.
    pub fn origin(mut self, window: impl Into<String>) -> Self {
        self.origin = Some(window.into());
        self
    }

    /// Which instance opens: `"new"`, or an instance's id.
    pub fn instance(mut self, instance: impl Into<String>) -> Self {
        self.instance = Some(instance.into());
        self
    }

    /// The tab group it joins, by one of its panels ([`OpenPlace::Here`]).
    pub fn group(mut self, panel: impl Into<String>) -> Self {
        self.group = Some(panel.into());
        self
    }
}

/// A panel is asked open (`pop.panel.open`); its listeners say what they
/// did, one line each, in the value.
#[derive(Debug)]
pub struct PanelOpen;
impl Point for PanelOpen {
    const KIND: PointKind = PointKind::Request;
    const ID: PointId = PointId::new("pop.panel.open");
    type Input = PanelOpenAsk;
    type Value = Vec<String>;
}

/// Where a panel opening goes, asked of the application
/// ([`PanelHome`]): the panel and the window it is asked from.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PanelHomeAsk {
    /// The panel's id.
    pub panel: String,
    /// The window the opening is asked from, by id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub origin: Option<String>,
}

/// The window a panel opening goes to (`pop.panel.home`), the
/// application's choice over rule A: the value is a window's id (`main`
/// for the main window), `None` while no listener picks one. A window
/// that is not shown is passed over. egui-pop has no listener of its own.
#[derive(Debug)]
pub struct PanelHome;
impl Point for PanelHome {
    const KIND: PointKind = PointKind::Alter;
    const ID: PointId = PointId::new("pop.panel.home");
    type Input = PanelHomeAsk;
    type Value = Option<String>;
}

/// Which area a panel opening goes to, asked of the application
/// ([`PanelHomeArea`]): the panel and the window it opens in.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PanelHomeAreaAsk {
    /// The panel's id.
    pub panel: String,
    /// The window it opens in, by id (`main` for the main window): the
    /// one `pop.panel.home` answered, else the one it is asked from.
    pub window: String,
}

/// The area a panel opening docks in (`pop.panel.home_area`), the
/// application's choice over the panel's declared area: asked after
/// [`PanelHome`], so an application answering a window there may answer
/// its area here. `None` while no listener picks one: the declared area.
/// Used where the declared area would be (a panel back to its last place
/// stays there; an area named by the ask wins); an area the panel's rules
/// refuse is passed over. egui-pop has no listener of its own.
#[derive(Debug)]
pub struct PanelHomeArea;
impl Point for PanelHomeArea {
    const KIND: PointKind = PointKind::Alter;
    const ID: PointId = PointId::new("pop.panel.home_area");
    type Input = PanelHomeAreaAsk;
    type Value = Option<Area>;
}

/// The panel opening points, in the order [`super::order_dump`] prints
/// them.
pub const PANEL_OPEN_POINTS: [&str; 3] = [
    PanelOpen::ID.as_str(),
    PanelHome::ID.as_str(),
    PanelHomeArea::ID.as_str(),
];

/// The workbench's listener of `pop.panel.open`: opens the panel through
/// the `workbench.show` step.
pub const PANEL_OPEN: &str = "pop.workbench.panel_open";

/// Registers the workbench's listener of `pop.panel.open`.
pub(super) fn install(kernel: &dyn Bus) {
    let listened =
        kernel.listen::<PanelOpen>(PANEL_OPEN, ListenOpts::new().owner(OWNER), |ask, did| {
            let Some(app) = asking() else {
                return Ok(());
            };
            let panel = PanelId::new(&ask.panel).map_err(|e| e.to_string())?;
            let group = match &ask.group {
                Some(g) => Some(PanelId::new(g).map_err(|e| e.to_string())?),
                None => None,
            };
            // An instance named opens as the panel it is.
            let panel = match ask.instance.as_deref() {
                None | Some("new") => panel,
                Some(id) => {
                    let id = PanelId::new(id).map_err(|e| e.to_string())?;
                    if id.kind() != panel.kind() {
                        return Err(format!("`{id}` is no instance of `{panel}`").into());
                    }
                    id
                }
            };
            let change = match (ask.instance.as_deref(), ask.place, group) {
                (Some("new"), place, group) => Change::NewInstance(panel.clone(), place, group),
                (_, OpenPlace::Last, _) => Change::Show(panel.clone()),
                (_, place, group) => Change::Open(panel.clone(), place, group),
            };
            // The window it is asked from, and the application's choice.
            let origin = ask
                .origin
                .clone()
                .unwrap_or_else(|| crate::workbench::window_areas::current_window(&app));
            let home = super::emit_with::<PanelHome>(
                &app,
                PanelHomeAsk {
                    panel: panel.to_string(),
                    origin: Some(origin.clone()),
                },
                None,
            );
            let area = super::emit_with::<PanelHomeArea>(
                &app,
                PanelHomeAreaAsk {
                    panel: panel.to_string(),
                    window: home.clone().unwrap_or_else(|| origin.clone()),
                },
                None,
            );
            let from = crate::workbench::window_areas::OpenFrom {
                origin: Some(origin),
                home,
                area,
            };
            match app.change_workbench_from(change, Some(from)) {
                Some(Outcome::Done(Ok(out))) => {
                    let opened = out
                        .get("instance")
                        .and_then(serde_json::Value::as_str)
                        .map_or_else(|| panel.to_string(), str::to_string);
                    did.push(format!("{PANEL_OPEN}: `{opened}` opened"));
                    Ok(())
                }
                Some(Outcome::Done(Err(e))) => Err(e.into()),
                Some(Outcome::Vetoed { by, reason }) => {
                    Err(format!("stopped by `{by}`: {reason}").into())
                }
                None => {
                    did.push(format!("{PANEL_OPEN}: `{panel}` queued"));
                    Ok(())
                }
            }
        });
    debug_assert!(listened.is_ok(), "{listened:?}");
}
