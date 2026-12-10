//! Describing UI from Luau: `ui.<kind>{ ... }` builds an element table, its
//! named fields the properties and its list part the children, so
//!
//! ```lua
//! ui.popover{ title = "Town",
//!   ui.number{ label = "Spacing (m)", bind = "town.spacing", value = 24 },
//!   ui.button{ label = "Run", action = "run:town" } }
//! ```
//!
//! is the same [`Element`] Rust would build. The functions only make plain
//! tables; nothing is drawn or run from Luau.
use mlua::{Lua, LuaSerdeExt, Table, Value};

use super::Element;

const MODULE: &str = r#"
local ui = {}
local function make(kind)
  return function(t)
    local out = { type = kind }
    local at = {}
    for k, v in pairs(t or {}) do
      if type(k) == "number" then
        -- `cond and ui.x{} or nil` leaves a hole, and `cond and ui.x{}` a
        -- false: both are no child.
        if v then table.insert(at, k) end
      else
        out[k] = v
      end
    end
    if #at > 0 then
      table.sort(at)
      local children = {}
      for _, k in ipairs(at) do
        local v = t[k]
        -- A list of children counts as its children, so loops can build them.
        if type(v) == "table" and v.type == nil then
          for _, c in ipairs(v) do table.insert(children, c) end
        else
          table.insert(children, v)
        end
      end
      out.children = children
    end
    return out
  end
end
-- A kind by a name that is not a valid field.
function ui.element(kind, t) return make(kind)(t) end
-- Any other name is a kind: one the host does not draw is reported when it
-- is drawn, in place.
return setmetatable(ui, { __index = function(_, kind) return make(kind) end })
"#;

/// The `ui` table: `ui.<kind>` for every kind.
pub fn module(lua: &Lua) -> mlua::Result<Table> {
    lua.load(MODULE).set_name("ui").eval()
}

/// What a Luau function returned, as elements: one element, a list of
/// them, or nothing (`nil`).
pub fn elements(lua: &Lua, value: Value) -> Result<Vec<Element>, String> {
    let one = matches!(&value, Value::Table(t) if t.contains_key("type").unwrap_or(false));
    match value {
        Value::Nil => Ok(Vec::new()),
        value if one => lua
            .from_value::<Element>(value)
            .map(|e| vec![e])
            .map_err(|e| e.to_string()),
        value => lua
            .from_value::<Vec<Element>>(value)
            .map_err(|e| e.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::element::props;

    fn eval(source: &str) -> Result<Vec<Element>, String> {
        let lua = Lua::new();
        let ui = module(&lua).map_err(|e| e.to_string())?;
        lua.globals().set("ui", ui).map_err(|e| e.to_string())?;
        let value: Value = lua.load(source).eval().map_err(|e| e.to_string())?;
        elements(&lua, value)
    }

    #[test]
    fn luau_builds_the_same_elements_as_rust() -> Result<(), String> {
        let made = eval(
            r#"return ui.popover{ title = "Town",
                 ui.number{ label = "Spacing", bind = "spacing", value = 24 },
                 ui.button{ label = "Run", action = "run:town" } }"#,
        )?;
        let expected = Element::of(props::Popover {
            title: Some("Town".into()),
            icon: None,
        })
        .children([
            Element::of(props::Number {
                label: "Spacing".into(),
                bind: "spacing".into(),
                value: 24.0,
                ..Default::default()
            }),
            Element::of(props::Button {
                label: "Run".into(),
                action: "run:town".into(),
                ..Default::default()
            }),
        ]);
        assert_eq!(made.len(), 1);
        // Luau leaves out what Rust writes as defaults; the typed props agree.
        let (a, b) = (&made[0], &expected);
        assert_eq!(a.kind, b.kind);
        assert_eq!(a.props::<props::Popover>()?, b.props::<props::Popover>()?);
        assert_eq!(
            a.children[0].props::<props::Number>()?,
            b.children[0].props::<props::Number>()?
        );
        assert_eq!(
            a.children[1].props::<props::Button>()?,
            b.children[1].props::<props::Button>()?
        );
        Ok(())
    }

    #[test]
    fn missing_children_are_skipped_and_lists_spread() -> Result<(), String> {
        let made = eval(
            r#"local rows = { ui.row{}, ui.row{} }
               return ui.popover{ false, nil, ui.button{ label = "a" }, rows }"#,
        )?;
        let kinds: Vec<_> = made[0].children.iter().map(|c| c.kind.as_str()).collect();
        assert_eq!(kinds, ["button", "row", "row"]);
        Ok(())
    }

    #[test]
    fn a_list_or_nothing_is_fine() -> Result<(), String> {
        let two = eval(r#"return { ui.row{}, ui.row{} }"#)?;
        assert_eq!(two.len(), 2);
        assert!(eval("return nil")?.is_empty());
        assert!(eval("return {}")?.is_empty());
        Ok(())
    }

    #[test]
    fn a_kind_by_name_and_a_bad_return_are_reported() -> Result<(), String> {
        let dial = eval(r#"return ui.element("dial", { turns = 3 })"#)?;
        assert_eq!(dial[0].kind, "dial");
        assert!(eval("return 4").is_err());
        Ok(())
    }
}
