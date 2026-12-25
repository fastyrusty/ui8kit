//! A closed vocabulary of Tailwind-style aliases for native tokens.
use crate::*;

fn role(key: &str) -> Result<Role, String> {
    ROLES
        .iter()
        .find_map(|(name, role)| (*name == key).then_some(*role))
        .ok_or_else(|| format!("Unknown color role {key}"))
}
impl Atom {
    /// Resolve a class list once, before the atom enters the tree.
    pub fn classes(mut self, classes: &str) -> Result<Self, String> {
        for name in classes.split_whitespace() {
            self = match name {
                "text-xs" => self.face(Face::Caption),
                "text-base" => self.face(Face::Body),
                "text-lg" => self.face(Face::Lead),
                "text-2xl" => self.face(Face::Title),
                "text-3xl" => self.face(Face::Heading),
                "text-left" => self.align(Align::Left),
                "text-center" => self.align(Align::Center),
                "text-right" => self.align(Align::Right),
                "rounded-none" => self.radius(Radius::None),
                "rounded-sm" => self.radius(Radius::Small),
                "rounded-md" => self.radius(Radius::Control),
                "rounded-lg" => self.radius(Radius::Panel),
                "rounded-xl" => self.radius(Radius::Large),
                "rounded-full" => self.radius(Radius::Full),
                "shadow-none" => self.depth(Depth::Flat),
                "shadow-sm" => self.depth(Depth::Raised),
                "shadow-lg" => self.depth(Depth::Overlay),
                "border" => self.border(Role::Border),
                _ if name.starts_with("bg-") => self.fill(role(&name[3..])?),
                _ if name.starts_with("text-") => self.ink(role(&name[5..])?),
                _ if name.starts_with("border-") => self.border(role(&name[7..])?),
                _ => return Err(format!("Unknown native utility {name}")),
            }
        }
        Ok(self)
    }
}
impl Area {
    /// Tailwind spacing keys count 4 px steps. Layout accepts only full 8 px units.
    pub fn padded(self, class: &str) -> Result<Self, String> {
        let n = class
            .strip_prefix("p-")
            .and_then(|v| v.parse::<u16>().ok())
            .filter(|n| n % 2 == 0)
            .ok_or_else(|| format!("Expected an even padding key, got {class}"))?;
        let area = self.inset(i32::from(n / 2));
        if area.w <= 0 || area.h <= 0 {
            return Err("Padding consumes the entire area".into());
        }
        Ok(area)
    }
}
