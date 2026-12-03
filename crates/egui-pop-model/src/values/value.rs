//! A value and what it is: [`Value`], [`Type`] and [`Descriptor`].

use serde::{Deserialize, Serialize};
use serde_json::{Value as Json, json};

use crate::ids::OwnerId;

/// A value the store holds.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Value {
    Float(f64),
    Int(i64),
    Bool(bool),
    /// One of a descriptor's choices.
    Choice(String),
    /// Numbers that belong together (a colour, a matrix).
    Floats(Vec<f64>),
    /// Whole numbers that belong together.
    Ints(Vec<i64>),
    /// Free text.
    Text(String),
}

impl Value {
    pub fn as_f64(&self) -> Option<f64> {
        match self {
            Value::Float(v) => Some(*v),
            Value::Int(v) => Some(*v as f64),
            _ => None,
        }
    }

    pub fn as_i64(&self) -> Option<i64> {
        match self {
            Value::Int(v) => Some(*v),
            _ => None,
        }
    }

    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Value::Bool(v) => Some(*v),
            _ => None,
        }
    }

    pub fn as_choice(&self) -> Option<&str> {
        match self {
            Value::Choice(v) => Some(v),
            _ => None,
        }
    }

    pub fn as_text(&self) -> Option<&str> {
        match self {
            Value::Text(v) | Value::Choice(v) => Some(v),
            _ => None,
        }
    }

    /// As plain JSON (a number, a bool, a string, an array).
    pub fn to_json(&self) -> Json {
        match self {
            Value::Float(v) => json!(v),
            Value::Int(v) => json!(v),
            Value::Bool(v) => json!(v),
            Value::Choice(v) | Value::Text(v) => json!(v),
            Value::Floats(v) => json!(v),
            Value::Ints(v) => json!(v),
        }
    }

    /// Plain JSON as the type a path holds.
    pub fn from_json(ty: Type, json: &Json) -> Result<Value, String> {
        let wrong = || format!("{json} is not a {ty:?}");
        Ok(match ty {
            Type::Float => Value::Float(json.as_f64().ok_or_else(wrong)?),
            Type::Int => match json.as_i64() {
                Some(v) => Value::Int(v),
                None => Value::Float(json.as_f64().ok_or_else(wrong)?),
            },
            Type::Bool => Value::Bool(json.as_bool().ok_or_else(wrong)?),
            Type::Choice => Value::Choice(json.as_str().ok_or_else(wrong)?.into()),
            Type::Text => Value::Text(json.as_str().ok_or_else(wrong)?.into()),
            Type::Floats => Value::Floats(
                json.as_array()
                    .ok_or_else(wrong)?
                    .iter()
                    .map(|v| v.as_f64().ok_or_else(wrong))
                    .collect::<Result<_, _>>()?,
            ),
            Type::Ints => Value::Ints(
                json.as_array()
                    .ok_or_else(wrong)?
                    .iter()
                    .map(|v| v.as_i64().ok_or_else(wrong))
                    .collect::<Result<_, _>>()?,
            ),
        })
    }
}

/// The type of a value.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Type {
    Float,
    Int,
    Bool,
    Choice,
    Floats,
    Ints,
    Text,
}

/// What a path names: a directory or a file.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum PathKind {
    Dir,
    File,
}

/// A text that names a path on disk: what it names and, for a file, the
/// extensions accepted (none: any). A form shows it with a Browse button,
/// whose chooser [`title`](Self::title), [`purpose`](Self::purpose) and
/// [`filter_name`](Self::filter_name) the hint may give. Built with
/// [`PathHint::new`] or [`Descriptor::path`]: a field added later breaks
/// nobody.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[non_exhaustive]
pub struct PathHint {
    pub kind: PathKind,
    /// Without the dot, lowercase (`json`, `txt`).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub extensions: Vec<String>,
    /// The chooser's title, a task ("Choose the export folder"); none: the
    /// field's label.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// The key the chooser's last folder is remembered under; none: the
    /// form's command and the field's key.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub purpose: Option<String>,
    /// What the chooser calls the extensions' filter ("Enrolment files");
    /// none: the extensions joined.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter_name: Option<String>,
}

impl PathHint {
    /// A path of `kind`; for a file, the extensions accepted (none: any).
    pub fn new(kind: PathKind, extensions: &[&str]) -> Self {
        Self {
            kind,
            extensions: extensions.iter().map(|e| e.to_lowercase()).collect(),
            title: None,
            purpose: None,
            filter_name: None,
        }
    }

    /// The chooser's title, a task rather than the field's label.
    pub fn title(mut self, title: &str) -> Self {
        self.title = Some(title.into());
        self
    }

    /// The key the chooser's last folder is remembered under.
    pub fn purpose(mut self, key: &str) -> Self {
        self.purpose = Some(key.into());
        self
    }

    /// What the chooser calls the extensions' filter.
    pub fn filter_name(mut self, name: &str) -> Self {
        self.filter_name = Some(name.into());
        self
    }

    /// Whether a file's name has an accepted extension.
    pub fn accepts(&self, path: &std::path::Path) -> bool {
        self.extensions.is_empty()
            || path
                .extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| self.extensions.iter().any(|x| x.eq_ignore_ascii_case(e)))
    }
}

/// Who may write a path, besides the framework acting for a person (see
/// [`Store::set`](super::Store::set)).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Writers {
    /// Its owner alone: one writer per value (the default).
    #[default]
    Owner,
    /// Its owner and these.
    Also(Vec<OwnerId>),
    /// Anyone.
    Any,
}

impl Writers {
    pub fn is_owner(&self) -> bool {
        *self == Writers::Owner
    }

    /// Whether `writer` may write a path `owner` declared.
    pub fn allow(&self, owner: &OwnerId, writer: &OwnerId) -> bool {
        writer == owner
            || *writer == OwnerId::FRAMEWORK
            || match self {
                Writers::Owner => false,
                Writers::Also(list) => list.contains(writer),
                Writers::Any => true,
            }
    }
}

/// What a value is and how it is shown and moved.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[non_exhaustive]
pub struct Descriptor {
    #[serde(rename = "type")]
    pub ty: Type,
    pub label: String,
    pub description: String,
    pub default: Value,
    /// What the value can be, at most.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hard: Option<(f64, f64)>,
    /// What a slider spans; past it up to `hard` only when forced.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub soft: Option<(f64, f64)>,
    pub step: f64,
    pub coarse: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
    /// Shown value = value × scale.
    pub display_scale: f64,
    /// Decimals shown.
    pub precision: u32,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub choices: Vec<String>,
    /// How many values a list holds at most.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<u32>,
    /// How many bytes a text holds at most.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub capacity: Option<u32>,
    /// A text that names a path on disk.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<PathHint>,
    /// Who may write it besides its owner.
    #[serde(skip_serializing_if = "Writers::is_owner")]
    pub writers: Writers,
    /// A secret (a token, a password): never written to a settings
    /// export, never read from one.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub sensitive: bool,
    /// The host's value scopes it may also be set for, above `app`
    /// (opt-in, [`crate::admin::ValueScope`]); empty: app-wide only.
    ///
    /// <div class="warning">Experimental: may change in any release
    /// (docs/stability.md).</div>
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub scopes: Vec<crate::admin::ValueScope>,
    /// Not a value but a read-only line, its words the label
    /// ([`Descriptor::note`]): a dialog's form shows it under the fields
    /// before it and answers no value for it.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub note: bool,
}

/// Decimals enough to show one step.
fn precision_of(step: f64) -> u32 {
    if step >= 1.0 || step <= 0.0 {
        0
    } else {
        (-step.log10()).ceil() as u32
    }
}

impl Descriptor {
    fn base(ty: Type, label: &str, default: Value) -> Self {
        Self {
            ty,
            label: label.into(),
            description: String::new(),
            default,
            hard: None,
            soft: None,
            step: 1.0,
            coarse: 10.0,
            unit: None,
            display_scale: 1.0,
            precision: 0,
            choices: Vec::new(),
            count: None,
            capacity: None,
            path: None,
            writers: Writers::Owner,
            sensitive: false,
            scopes: Vec::new(),
            note: false,
        }
    }

    /// A read-only line of a form, what the command will also do ("Also
    /// updates 2 templates"): the forms' counterpart of the admin forms'
    /// `note` field kind.
    pub fn note(text: &str) -> Self {
        Self {
            note: true,
            ..Self::base(Type::Text, text, Value::Text(String::new()))
        }
    }

    /// A float in `[min, max]`, its fine step a hundredth of the range.
    pub fn float(label: &str, min: f64, max: f64, default: f64) -> Self {
        let step = if max > min { (max - min) / 100.0 } else { 0.01 };
        Self {
            hard: Some((min, max)),
            step,
            coarse: step * 10.0,
            precision: precision_of(step),
            ..Self::base(Type::Float, label, Value::Float(default))
        }
    }

    pub fn int(label: &str, min: i64, max: i64, default: i64) -> Self {
        Self {
            hard: Some((min as f64, max as f64)),
            ..Self::base(Type::Int, label, Value::Int(default))
        }
    }

    pub fn bool(label: &str, default: bool) -> Self {
        Self::base(Type::Bool, label, Value::Bool(default))
    }

    pub fn choice(label: &str, choices: &[&str], default: &str) -> Self {
        Self {
            choices: choices.iter().map(|c| c.to_string()).collect(),
            ..Self::base(Type::Choice, label, Value::Choice(default.into()))
        }
    }

    pub fn text(label: &str, default: &str) -> Self {
        Self::base(Type::Text, label, Value::Text(default.into()))
    }

    /// Floats in `[min, max]`, at most `count` of them.
    pub fn floats(label: &str, count: u32, min: f64, max: f64, default: &[f64]) -> Self {
        let step = if max > min { (max - min) / 100.0 } else { 0.01 };
        Self {
            hard: Some((min, max)),
            count: Some(count),
            step,
            coarse: step * 10.0,
            precision: precision_of(step),
            ..Self::base(Type::Floats, label, Value::Floats(default.to_vec()))
        }
    }

    /// Ints in `[min, max]`, at most `count` of them.
    pub fn ints(label: &str, count: u32, min: i64, max: i64, default: &[i64]) -> Self {
        Self {
            hard: Some((min as f64, max as f64)),
            count: Some(count),
            ..Self::base(Type::Ints, label, Value::Ints(default.to_vec()))
        }
    }

    /// A text naming a directory or a file, empty by default; for a file,
    /// the extensions accepted (none: any).
    pub fn path(label: &str, kind: PathKind, extensions: &[&str]) -> Self {
        Self {
            path: Some(PathHint::new(kind, extensions)),
            ..Self::base(Type::Text, label, Value::Text(String::new()))
        }
    }

    /// A path's chooser title, a task ("Open a workspace") rather than the
    /// field's label; nothing for a value that names no path.
    pub fn dialog_title(mut self, title: &str) -> Self {
        self.path = self.path.map(|p| p.title(title));
        self
    }

    /// The key a path's chooser remembers its last folder under (default:
    /// the form's command and the field's key); nothing for a value that
    /// names no path.
    pub fn dialog_purpose(mut self, key: &str) -> Self {
        self.path = self.path.map(|p| p.purpose(key));
        self
    }

    /// What a path's chooser calls its extensions' filter ("Enrolment
    /// files"); nothing for a value that names no path.
    pub fn filter_name(mut self, name: &str) -> Self {
        self.path = self.path.map(|p| p.filter_name(name));
        self
    }

    pub fn description(mut self, text: &str) -> Self {
        self.description = text.into();
        self
    }

    /// The range a slider spans, within the hard range.
    pub fn soft(mut self, lo: f64, hi: f64) -> Self {
        self.soft = Some(match self.hard {
            Some((min, max)) => (lo.max(min), hi.min(max)),
            None => (lo, hi),
        });
        self
    }

    /// The fine step (the coarse one becomes ten of them).
    pub fn step(mut self, step: f64) -> Self {
        self.step = step;
        self.coarse = step * 10.0;
        self.precision = precision_of(step);
        self
    }

    pub fn coarse(mut self, coarse: f64) -> Self {
        self.coarse = coarse;
        self
    }

    pub fn unit(mut self, unit: &str) -> Self {
        self.unit = Some(unit.into());
        self
    }

    /// Shown value = value × scale, with so many decimals.
    pub fn display(mut self, scale: f64, precision: u32) -> Self {
        self.display_scale = scale;
        self.precision = precision;
        self
    }

    /// At most so many bytes of text.
    pub fn capacity(mut self, bytes: u32) -> Self {
        self.capacity = Some(bytes);
        self
    }

    /// Lets these write it too, besides its owner (one writer per value
    /// otherwise).
    pub fn writers(mut self, writers: &[OwnerId]) -> Self {
        self.writers = Writers::Also(writers.to_vec());
        self
    }

    /// Lets anyone write it.
    pub fn any_writer(mut self) -> Self {
        self.writers = Writers::Any;
        self
    }

    /// Opts into host value scopes: the settings app offers "Set for"
    /// with `app` and these (those the host has open).
    ///
    /// <div class="warning">Experimental: may change in any release
    /// (docs/stability.md).</div>
    pub fn scopes(mut self, scopes: &[crate::admin::ValueScope]) -> Self {
        self.scopes = scopes.to_vec();
        self
    }

    /// A secret: left out of settings exports and refused from them.
    pub fn sensitive(mut self) -> Self {
        self.sensitive = true;
        self
    }

    /// Checks a value read from outside (an imported file) against what
    /// the value can be: its type, its hard range (refused, never
    /// clamped), its choices, its count and its capacity. The value as
    /// the store holds it, or why not.
    pub fn accept(&self, json: &Json) -> Result<Value, String> {
        let v = Value::from_json(self.ty, json)?;
        let (lo, hi) = self.hard.unwrap_or((f64::NEG_INFINITY, f64::INFINITY));
        let number = |x: f64| -> Result<(), String> {
            if !x.is_finite() {
                Err(format!("{x} is not a number"))
            } else if x < lo {
                Err(format!("{x} is below {lo}"))
            } else if x > hi {
                Err(format!("{x} is above {hi}"))
            } else {
                Ok(())
            }
        };
        let count = |n: usize| match self.count {
            Some(max) if n > max as usize => Err(format!("{n} values, at most {max}")),
            _ => Ok(()),
        };
        match &v {
            Value::Float(x) if self.ty == Type::Int => {
                return Err(format!("{x} is not a whole number"));
            }
            Value::Float(x) => number(*x)?,
            Value::Int(x) => number(*x as f64)?,
            Value::Floats(xs) => {
                count(xs.len())?;
                xs.iter().try_for_each(|x| number(*x))?;
            }
            Value::Ints(xs) => {
                count(xs.len())?;
                xs.iter().try_for_each(|x| number(*x as f64))?;
            }
            Value::Choice(c) if !self.choices.contains(c) => {
                return Err(format!("`{c}` is not one of {}", self.choices.join(", ")));
            }
            Value::Text(t) => {
                if let Some(n) = self.capacity.filter(|n| t.len() > *n as usize) {
                    return Err(format!("{} bytes, at most {n}", t.len()));
                }
            }
            Value::Bool(_) | Value::Choice(_) => {}
        }
        Ok(v)
    }

    /// The range a write is held to: the soft one unless forced.
    pub(crate) fn range(&self, force: bool) -> Option<(f64, f64)> {
        if force {
            self.hard
        } else {
            self.soft.or(self.hard)
        }
    }
}
