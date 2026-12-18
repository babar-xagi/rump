use std::fmt;

/// A diagnostic contains no user-supplied labels, keys or filesystem paths.
#[derive(Debug, PartialEq, Eq)]
pub struct Diagnostic {
    /// Stable identifier for this error within the experimental API.
    pub code: &'static str,
    /// Operation that failed, such as validation or packaging.
    pub stage: &'static str,
    /// Screen, widget, argument or output affected by the error.
    pub location: String,
    /// Description of the violated rule.
    pub rule: &'static str,
    /// A proposed corrective action.
    pub suggestion: &'static str,
}

impl Diagnostic {
    /// Construct a diagnostic without attaching raw application data.
    pub fn new(
        code: &'static str,
        stage: &'static str,
        location: impl Into<String>,
        rule: &'static str,
        suggestion: &'static str,
    ) -> Self {
        Self {
            code,
            stage,
            location: location.into(),
            rule,
            suggestion,
        }
    }
}

impl fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} [{}] {} — {}. {}",
            self.code, self.stage, self.location, self.rule, self.suggestion
        )
    }
}
impl std::error::Error for Diagnostic {}

/// Integer operations supported by both the preview and generated Android code.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// Signed 32-bit wrapping addition, including negative amounts.
    Add(i32),
    /// Restore the initial value.
    Reset,
}

impl Action {
    pub(crate) fn apply(self, value: i32, initial: i32) -> i32 {
        match self {
            Self::Add(n) => value.wrapping_add(n),
            Self::Reset => initial,
        }
    }
}

enum Item {
    Text(String, u8, u32),
    Counter(String, i32),
    Button(String, String, Action),
}

/// A single scrolling column. All colors are 24-bit RGB and sizes are in sp.
pub struct Screen {
    package: String,
    title: String,
    bg: u32,
    items: Vec<Item>,
}

const DEFAULT_COUNTER: &str = "counter";

impl Screen {
    /// Start a screen with a dotted Android package ID and a launcher title.
    pub fn new(package: &str, title: &str) -> Self {
        Self {
            package: package.into(),
            title: title.into(),
            bg: 0x10243a,
            items: vec![],
        }
    }
    /// Set the opaque background using a 24-bit RGB value.
    pub fn background(mut self, rgb: u32) -> Self {
        self.bg = rgb;
        self
    }
    /// Append a noninteractive label with a size in sp and a 24-bit RGB color.
    pub fn text(mut self, label: &str, sp: u8, rgb: u32) -> Self {
        self.items.push(Item::Text(label.into(), sp, rgb));
        self
    }
    /// Declare the default slot named `counter` and display its initial value.
    pub fn counter(self, initial: i32) -> Self {
        self.named_counter(DEFAULT_COUNTER, initial)
    }
    /// Declare the screen's one integer slot and its display.
    pub fn named_counter(mut self, key: &str, initial: i32) -> Self {
        self.items.push(Item::Counter(key.into(), initial));
        self
    }
    /// Append a button bound to the default counter.
    pub fn button(self, label: &str, action: Action) -> Self {
        self.button_for(label, DEFAULT_COUNTER, action)
    }
    /// Bind to a named counter. The declaration may follow the button.
    pub fn button_for(mut self, label: &str, key: &str, action: Action) -> Self {
        self.items
            .push(Item::Button(label.into(), key.into(), action));
        self
    }
}

/// A host-side application definition. The current backend supports one screen.
pub struct App {
    home: Screen,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct ScreenId(&'static str);
const HOME: ScreenId = ScreenId("Home");

#[derive(Debug, Clone, Copy)]
pub(crate) struct NodeId(usize);
#[derive(Debug, Clone, Copy)]
pub(crate) struct ActionId(usize);
#[derive(Debug, Clone, Copy)]
pub(crate) struct StateId(usize);

#[derive(Clone, Copy)]
struct Location(ScreenId, NodeId);

impl fmt::Display for Location {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self(ScreenId(screen), NodeId(index)) = *self;
        write!(f, "{screen}.items[{index}]")
    }
}

// This backend accepts one column and leaf children only. Nested containers and
// cyclic graphs cannot be constructed. All state operations are typed as i32.
pub(crate) struct Column {
    pub(crate) bg: u32,
    pub(crate) children: Vec<Node>,
}
pub(crate) struct Node {
    id: NodeId,
    pub(crate) widget: Widget,
}
pub(crate) enum Widget {
    Text(String, u8, u32),
    Counter(StateId),
    Button(String, ActionId),
}
struct Slot {
    key: String,
    initial: i32,
}
pub(crate) struct Binding {
    pub(crate) target: StateId,
    pub(crate) action: Action,
}

/// Validated input to preview and Android emission. Construct via [App::validate].
pub struct Model {
    pub(crate) package: String,
    pub(crate) title: String,
    pub(crate) root: Column,
    states: Vec<Slot>,
    pub(crate) actions: Vec<Binding>,
}

impl App {
    /// Wrap the home screen for validation.
    pub fn new(home: Screen) -> Self {
        Self { home }
    }

    /// Resolve all references and check Android limits before preview or compilation.
    ///
    /// # Errors
    /// Returns the first invalid label, color, package, widget count or state binding.
    pub fn validate(self) -> Result<Model, Diagnostic> {
        let Screen {
            package,
            title,
            bg,
            items,
        } = self.home;
        if package.len() > 160 || !package.contains('.') || !package.split('.').all(identifier) {
            return Err(Diagnostic::new(
                "E101",
                "validate",
                "Home.package",
                "invalid Android package ID",
                "Use dotted ASCII names such as dev.example.app, up to 160 bytes.",
            ));
        }
        check_label(&title, "Home.title")?;
        if bg > 0xffffff {
            return Err(Diagnostic::new(
                "E103",
                "validate",
                "Home.background",
                "invalid RGB color",
                "Use a color between 0x000000 and 0xffffff.",
            ));
        }
        if !(1..=48).contains(&items.len()) {
            return Err(Diagnostic::new(
                "E104",
                "android",
                "Home.items",
                "unsupported widget count",
                "Use 1 to 48 widgets.",
            ));
        }

        let states = collect_states(&items)?;
        let mut actions = vec![];
        let mut children = vec![];
        for (i, item) in items.into_iter().enumerate() {
            let resolve = |key: &str| {
                states
                    .iter()
                    .position(|s| s.key == key)
                    .map(StateId)
                    .ok_or_else(|| {
                        Diagnostic::new(
                            "E102",
                            "resolve",
                            location(i),
                            "button refers to missing state",
                            "Declare a counter or select an existing key with button_for.",
                        )
                    })
            };
            let widget = match item {
                Item::Text(label, size, color) => {
                    check_label(&label, location(i))?;
                    if size == 0 || color > 0xffffff {
                        return Err(Diagnostic::new(
                            "E108",
                            "validate",
                            location(i),
                            "invalid text size or RGB color",
                            "Use 1 to 255 sp and a 24-bit RGB color.",
                        ));
                    }
                    Widget::Text(label, size, color)
                }
                Item::Counter(key, _) => Widget::Counter(resolve(&key)?),
                Item::Button(label, key, action) => {
                    check_label(&label, location(i))?;
                    let id = ActionId(actions.len());
                    actions.push(Binding {
                        target: resolve(&key)?,
                        action,
                    });
                    Widget::Button(label, id)
                }
            };
            children.push(Node {
                id: NodeId(i),
                widget,
            });
        }
        Ok(Model {
            package,
            title,
            root: Column { bg, children },
            states,
            actions,
        })
    }
}

fn location(index: usize) -> String {
    Location(HOME, NodeId(index)).to_string()
}

fn collect_states(items: &[Item]) -> Result<Vec<Slot>, Diagnostic> {
    // Collect declarations first so forward references work.
    let mut states = Vec::<Slot>::new();
    for (i, item) in items.iter().enumerate() {
        if let Item::Counter(key, initial) = item {
            if !identifier(key) || key.len() > 64 {
                return Err(Diagnostic::new("E105", "validate", location(i),
                        "invalid state key", "Start with an ASCII letter and use letters, digits or underscores, up to 64 bytes."));
            }
            if states.iter().any(|s| s.key == *key) {
                return Err(Diagnostic::new(
                    "E106",
                    "resolve",
                    location(i),
                    "duplicate state key",
                    "Declare each counter only once.",
                ));
            }
            states.push(Slot {
                key: key.clone(),
                initial: *initial,
            });
        }
    }
    if states.len() > 1 {
        return Err(Diagnostic::new(
            "E107",
            "android",
            "Home.items",
            "multiple counters are unsupported",
            "Use a single counter for all buttons.",
        ));
    }

    Ok(states)
}

fn identifier(s: &str) -> bool {
    s.starts_with(|c: char| c.is_ascii_alphabetic())
        && s.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')
}
fn check_label(s: &str, location: impl Into<String>) -> Result<(), Diagnostic> {
    if s.trim().is_empty() || s.len() > 500 || s.contains('\0') {
        return Err(Diagnostic::new(
            "E109",
            "validate",
            location,
            "invalid label",
            "Use 1 to 500 UTF-8 bytes with visible text and no NUL.",
        ));
    }
    Ok(())
}

impl ActionId {
    // Android view IDs and preview choices both start at 1.
    pub(crate) fn event(self) -> usize {
        self.0 + 1
    }
}

impl Model {
    pub(crate) fn initial(&self, id: StateId) -> i32 {
        self.states[id.0].initial
    }
    pub(crate) fn start(&self) -> i32 {
        self.states.first().map_or(0, |s| s.initial)
    }

    /// Stable, label-free summary for model review. Includes declared state keys.
    pub fn dump(&self) -> String {
        use fmt::Write;
        let mut out = format!("{} Column bg={:06x}\n", HOME.0, self.root.bg);
        for slot in &self.states {
            writeln!(out, "state {}: i32 = {}", slot.key, slot.initial).unwrap();
        }
        for node in &self.root.children {
            write!(out, "  {} ", Location(HOME, node.id)).unwrap();
            match &node.widget {
                Widget::Text(_, sp, rgb) => writeln!(out, "Text {sp}sp {rgb:06x}"),
                Widget::Counter(id) => writeln!(out, "Counter {}", self.states[id.0].key),
                Widget::Button(_, id) => {
                    let binding = &self.actions[id.0];
                    writeln!(
                        out,
                        "Button #{} {:?} -> {}",
                        id.event(),
                        binding.action,
                        self.states[binding.target.0].key
                    )
                }
            }
            .unwrap();
        }
        out
    }
}
