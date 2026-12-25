// The pinned UI8Kit file is the only source for upstream part names and prop signatures.
use serde_json::Value;
use std::{env, fmt::Write, fs, path::PathBuf};
fn field(name: &str) -> String {
    let mut out = String::new();
    for (i, c) in name.chars().enumerate() {
        if i > 0 && c.is_uppercase() && name.as_bytes()[i - 1].is_ascii_lowercase() {
            out.push('_')
        }
        out.push(c.to_ascii_lowercase());
    }
    if matches!(out.as_str(), "type" | "for") {
        out.push('_')
    }
    out
}
fn main() {
    for dir in ["specs", "assets/icons", "foundations"] {
        println!("cargo:rerun-if-changed=../../{dir}")
    }
    let read = |f: &str| -> Value {
        serde_json::from_str(&fs::read_to_string(format!("../../specs/{f}.json")).unwrap()).unwrap()
    };
    let source = read("primitives");
    assert_eq!(source["specVersion"], "3.7.2");
    let mut families = source["primitives"].as_array().unwrap().clone();
    families.push(read("slot"));
    let mut src = String::new();
    let mut docs = String::from("pub const PARTS:&[PartDoc]=&[");
    let mut parts = vec![];
    let mut conversions = String::new();
    for family in families {
        let family_name = family["parts"][0]["name"].as_str().unwrap();
        for part in family["parts"].as_array().unwrap() {
            let name = part["name"].as_str().unwrap();
            parts.push(name.to_string());
            write!(docs,"PartDoc{{family:{family_name:?},name:{name:?},description:{:?},children:{},props:&[",part["docs"].as_str().unwrap_or(""),part["acceptsChildren"].as_bool().unwrap_or(false)).unwrap();
            writeln!(
                src,
                "#[derive(Debug,Clone,Default)] pub struct {name}Props{{"
            )
            .unwrap();
            let mut fields = String::new();
            for p in part["props"].as_array().unwrap() {
                let n = p["name"].as_str().unwrap();
                let ty = p["type"].as_str().unwrap();
                let ident = field(n);
                let kind = match ty {
                    "bool" => "bool",
                    "items" => "Vec<SelectOptionItem>",
                    "string" => "String",
                    _ => panic!("unmapped {ty}"),
                };
                let args = p["enum"]
                    .as_array()
                    .map(|a| a.iter().map(|s| s.as_str().unwrap()).collect::<Vec<_>>())
                    .unwrap_or_default();
                let info = p["docs"].as_str().unwrap_or("");
                let required = p["required"] == true;
                let nullable = p["nullable"] == true;
                write!(docs,"PropDoc{{name:{n:?},field:{ident:?},ty:{ty:?},required:{required},nullable:{nullable},options:&{args:?},description:{info:?}}},").unwrap();
                let rust_type = if nullable {
                    format!("Option<{kind}>")
                } else {
                    kind.to_owned()
                };
                writeln!(src, "#[doc={n:?}] pub {ident}:{rust_type},").unwrap();
                let val = match ty {
                    "items" => format!("values.options=_source.{ident};"),
                    "bool" if nullable => {
                        format!("if let Some(b)=_source.{ident}{{values.flags.insert({n:?},b);}}")
                    }
                    "bool" => format!("values.flags.insert({n:?},_source.{ident});"),
                    _ => format!("values.values.insert({n:?},_source.{ident});"),
                };
                fields.push_str(&val);
                fields.push('\n');
            }
            src.push_str("}\n");
            let body = if fields.is_empty() {
                format!("Props::new(Part::{name})")
            } else {
                format!("let mut values=Props::new(Part::{name});{fields}values")
            };
            writeln!(
                conversions,
                "impl From<{name}Props> for Props{{fn from(_source:{name}Props)->Props{{{body}}}}}"
            )
            .unwrap();
            docs.push_str("]},");
        }
    }
    docs.push_str("];");
    writeln!(
        src,
        "#[derive(Debug,Clone,Copy,Eq,PartialEq)] #[repr(usize)] pub enum Part{{{}}}",
        parts.join(",")
    )
    .unwrap();
    src += &conversions;
    src += &docs;
    let mut roles = Vec::new();
    let mut colors = Vec::new();
    let mut roles_src = String::new();
    for line in fs::read_to_string("../../foundations/colors.txt")
        .unwrap()
        .lines()
        .skip(1)
    {
        let cells = line.split_whitespace().collect::<Vec<_>>();
        assert_eq!(cells.len(), 5);
        let n = cells[0]
            .split('-')
            .map(|c| c[0..1].to_uppercase() + &c[1..])
            .collect::<String>();
        roles.push(n.clone());
        let xs = cells[1..]
            .iter()
            .map(|s| u32::from_str_radix(s, 16).unwrap())
            .collect::<Vec<_>>();
        colors.push(format!("{xs:?}"));
        write!(roles_src, "({:?},Role::{n}),", cells[0]).unwrap();
    }
    writeln!(
        src,
        "#[derive(Debug,Clone,Copy,Eq,PartialEq)] #[repr(usize)]pub enum Role{{{}}}
 pub const ROLES:&[(&str,Role)]=&[{roles_src}]; pub const PALETTE:&[[u32;4]]=&[{}];",
        roles.join(","),
        colors.join(",")
    )
    .unwrap();
    let mut icons = fs::read_dir("../../assets/icons")
        .unwrap()
        .filter_map(|x| {
            x.unwrap()
                .file_name()
                .into_string()
                .ok()?
                .strip_suffix(".svg")
                .map(str::to_owned)
        })
        .collect::<Vec<_>>();
    icons.sort();
    src += "pub const ICONS:&[(&str,&str)]=&[";
    for name in icons {
        write!(src,"({name:?},include_str!(concat!(env!(\"CARGO_MANIFEST_DIR\"),\"/../../assets/icons/{name}.svg\"))),").unwrap()
    }
    src += "];";
    fs::write(
        PathBuf::from(env::var("OUT_DIR").unwrap()).join("kit.rs"),
        src,
    )
    .unwrap();
}
