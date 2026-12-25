//! Deterministic accessibility tree for UI8Kit scenes and interactive controls.

use crate::Rect;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum A11yRole {
    Window,
    Toolbar,
    Region,
    Button,
    TextInput,
    CheckBox,
    Switch,
    Tab,
    List,
    ListItem,
    Tree,
    TreeItem,
    Heading,
    StaticText,
    Group,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct A11yNode {
    pub id: String,
    pub role: A11yRole,
    pub label: String,
    pub value: Option<String>,
    pub bounds: Rect,
    pub focused: bool,
    pub disabled: bool,
    pub invalid: bool,
    pub checked: Option<bool>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct A11yTree {
    pub nodes: Vec<A11yNode>,
}

impl A11yTree {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push(&mut self, node: A11yNode) {
        self.nodes.push(node);
    }

    pub fn find(&self, id: &str) -> Option<&A11yNode> {
        self.nodes.iter().find(|n| n.id == id)
    }

    pub fn focused(&self) -> Option<&A11yNode> {
        self.nodes.iter().find(|n| n.focused)
    }

    pub fn focusable_ids(&self) -> Vec<&str> {
        self.nodes
            .iter()
            .filter(|n| {
                !n.disabled
                    && matches!(
                        n.role,
                        A11yRole::Button
                            | A11yRole::TextInput
                            | A11yRole::CheckBox
                            | A11yRole::Switch
                            | A11yRole::Tab
                            | A11yRole::TreeItem
                    )
            })
            .map(|n| n.id.as_str())
            .collect()
    }
}
