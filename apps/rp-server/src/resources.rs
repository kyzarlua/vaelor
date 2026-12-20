use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap};
use std::path::{Component, Path, PathBuf};
use std::rc::Rc;
use std::time::Instant;

use mlua::{Function, IntoLuaMulti, Lua, LuaSerdeExt, SerializeOptions, Table, Value};

pub struct View {
    pub account: String,
    pub name: Option<String>,
    pub pos: [f32; 3],
    pub role: Option<String>,
}

pub enum Action {
    Line(i64, String),
    Client(i64, String),
    Drop(u32, String),
    Log(String),
}

#[derive(Default)]
struct Shared {
    players: BTreeMap<u32, View>,
    clock: i64,
    actions: Vec<Action>,
    kvp: HashMap<String, BTreeMap<String, String>>,
}

pub struct Host {
    lua: Lua,
    shared: Rc<RefCell<Shared>>,
    root: PathBuf,
    pub started: Vec<String>,
}

fn escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('\t', "\\t").replace('\n', "\\n").replace('\r', "")
}

fn unescape(s: &str) -> String {
    let mut out = String::new();
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('t') => out.push('\t'),
            Some('n') => out.push('\n'),
            Some(other) => out.push(other),
            None => {}
        }
    }
    out
}

fn valid_name(name: &str) -> bool {
    !name.is_empty() && name.len() <= 48 && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

fn inside(base: &Path, file: &str) -> Option<PathBuf> {
    let rel = Path::new(file);
    rel.components().all(|c| matches!(c, Component::Normal(_))).then(|| base.join(rel))
}

impl Host {
    pub fn new(root: &Path) -> Host {
        let host = Host { lua: Lua::new(), shared: Rc::default(), root: root.to_path_buf(), started: Vec::new() };
        if let Err(e) = host.install() {
            host.shared.borrow_mut().actions.push(Action::Log(format!("[lua] démarrage impossible : {e}")));
        }
        host
    }

    fn install(&self) -> mlua::Result<()> {
        let lua = &self.lua;
        let n = lua.create_table()?;
        let s = self.shared.clone();
        n.set(
            "log",
            lua.create_function(move |_, text: String| {
                s.borrow_mut().actions.push(Action::Log(text));
                Ok(())
            })?,
        )?;
        let s = self.shared.clone();
        n.set(
            "send",
            lua.create_function(move |_, (id, kind, title, text): (i64, String, String, String)| {
                let clean = |v: &str| v.replace(['\t', '\n', '\r'], " ");
                let line = format!("LINE {}\t{}\t{}", clean(&kind), clean(&title), clean(&text));
                s.borrow_mut().actions.push(Action::Line(id, line));
                Ok(())
            })?,
        )?;
        let s = self.shared.clone();
        n.set(
            "client",
            lua.create_function(move |_, (id, name, payload): (i64, String, String)| {
                let line = format!("EVENT {}\t{}", name.replace(['\t', '\n', ' '], "_"), payload.replace('\n', " "));
                s.borrow_mut().actions.push(Action::Client(id, line));
                Ok(())
            })?,
        )?;
        let s = self.shared.clone();
        n.set(
            "drop",
            lua.create_function(move |_, (id, reason): (i64, String)| {
                if let Ok(id) = u32::try_from(id) {
                    s.borrow_mut().actions.push(Action::Drop(id, reason));
                }
                Ok(())
            })?,
        )?;
        let s = self.shared.clone();
        n.set(
            "players",
            lua.create_function(move |lua, ()| {
                let shared = s.borrow();
                lua.create_sequence_from(shared.players.iter().filter(|(_, v)| v.name.is_some()).map(|(id, _)| *id))
            })?,
        )?;
        let s = self.shared.clone();
        n.set(
            "player",
            lua.create_function(move |lua, id: i64| {
                let shared = s.borrow();
                let Some(v) = u32::try_from(id).ok().and_then(|id| shared.players.get(&id)) else {
                    return Ok(Value::Nil);
                };
                let t = lua.create_table()?;
                t.set("account", v.account.as_str())?;
                t.set("name", v.name.clone().unwrap_or_else(|| v.account.clone()))?;
                t.set("ingame", v.name.is_some())?;
                t.set("role", v.role.clone())?;
                t.set("x", v.pos[0])?;
                t.set("y", v.pos[1])?;
                t.set("z", v.pos[2])?;
                Ok(Value::Table(t))
            })?,
        )?;
        let start = Instant::now();
        n.set("now", lua.create_function(move |_, ()| Ok(start.elapsed().as_millis() as i64))?)?;
        let s = self.shared.clone();
        n.set("clock", lua.create_function(move |_, ()| Ok(s.borrow().clock))?)?;
        n.set(
            "json_encode",
            lua.create_function(|_, v: Value| serde_json::to_string(&v).map_err(mlua::Error::external))?,
        )?;
        n.set(
            "json_decode",
            lua.create_function(|lua, text: String| {
                let v: serde_json::Value = serde_json::from_str(&text).map_err(mlua::Error::external)?;
                lua.to_value_with(&v, SerializeOptions::new().serialize_none_to_null(false).serialize_unit_to_null(false))
            })?,
        )?;
        let (s, root) = (self.shared.clone(), self.root.clone());
        let load = move |shared: &mut Shared, res: &str| {
            shared.kvp.entry(res.to_string()).or_insert_with(|| {
                std::fs::read_to_string(root.join("donnees").join(format!("{res}.kvp")))
                    .unwrap_or_default()
                    .lines()
                    .filter_map(|l| l.split_once('\t').map(|(k, v)| (unescape(k), unescape(v))))
                    .collect()
            });
        };
        let load2 = load.clone();
        n.set(
            "kvp_get",
            lua.create_function(move |_, (res, key): (String, String)| {
                let mut shared = s.borrow_mut();
                load(&mut shared, &res);
                Ok(shared.kvp[&res].get(&key).cloned())
            })?,
        )?;
        let s = self.shared.clone();
        let load3 = load2.clone();
        n.set(
            "kvp_keys",
            lua.create_function(move |lua, (res, prefix): (String, String)| {
                let mut shared = s.borrow_mut();
                load3(&mut shared, &res);
                lua.create_sequence_from(shared.kvp[&res].keys().filter(|k| k.starts_with(&prefix)).cloned())
            })?,
        )?;
        let s = self.shared.clone();
        let dir = self.root.join("donnees");
        let kvp_file = {
            let root = self.root.clone();
            move |res: &str| root.join("donnees").join(format!("{res}.kvp"))
        };
        n.set(
            "kvp_set",
            lua.create_function(move |_, (res, key, value): (String, String, Option<String>)| {
                let mut shared = s.borrow_mut();
                load2(&mut shared, &res);
                let map = shared.kvp.get_mut(&res).expect("loaded");
                match value {
                    Some(v) => map.insert(key, v),
                    None => map.remove(&key),
                };
                let text: String = map.iter().map(|(k, v)| format!("{}\t{}\n", escape(k), escape(v))).collect();
                let _ = std::fs::create_dir_all(&dir);
                std::fs::write(kvp_file(&res), text).map_err(mlua::Error::external)
            })?,
        )?;
        let root = self.root.join("resources");
        n.set(
            "read",
            lua.create_function(move |_, (res, file): (String, String)| {
                Ok(inside(&root.join(&res), &file).and_then(|p| std::fs::read_to_string(p).ok()))
            })?,
        )?;
        let root = self.root.join("resources");
        n.set(
            "write",
            lua.create_function(move |_, (res, file, text): (String, String, String)| {
                Ok(inside(&root.join(&res), &file).is_some_and(|p| {
                    p.parent().is_some_and(|d| std::fs::create_dir_all(d).is_ok()) && std::fs::write(p, text).is_ok()
                }))
            })?,
        )?;
        let file = self.root.join("convars.txt");
        n.set(
            "convar",
            lua.create_function(move |_, name: String| {
                let text = std::fs::read_to_string(&file).unwrap_or_default();
                Ok(text.lines().find_map(|l| {
                    let l = l.trim().strip_prefix("set ").unwrap_or(l.trim());
                    let (k, v) = l.split_once(char::is_whitespace)?;
                    (k == name).then(|| v.trim().trim_matches('"').to_string())
                }))
            })?,
        )?;
        let file = self.root.join("permissions.txt");
        n.set(
            "aces",
            lua.create_function(move |_, ()| {
                Ok(std::fs::read_to_string(&file).ok().map(|text| {
                    text.lines()
                        .filter_map(|l| {
                            let mut w = l.split_whitespace();
                            let role = w.next().filter(|r| !r.starts_with('#'))?;
                            Some(vec![role.to_string(), w.next()?.to_string(), w.next().unwrap_or("allow").to_string()])
                        })
                        .collect::<Vec<_>>()
                }))
            })?,
        )?;
        let file = self.root.join("convars.txt");
        n.set(
            "convar_set",
            lua.create_function(move |_, (name, value): (String, String)| {
                let text = std::fs::read_to_string(&file).unwrap_or_default();
                let mut out: Vec<String> = text
                    .lines()
                    .filter(|l| l.trim().strip_prefix("set ").unwrap_or(l.trim()).split_whitespace().next() != Some(&name))
                    .map(str::to_string)
                    .collect();
                out.push(format!("{name} {value}"));
                std::fs::write(&file, out.join("\n") + "\n").map_err(mlua::Error::external)
            })?,
        )?;
        lua.globals().set("__natives", n)?;
        lua.load(include_str!("prelude.lua")).set_name("prelude").exec()
    }

    fn log(&self, text: String) {
        self.shared.borrow_mut().actions.push(Action::Log(text));
    }

    pub fn sync(&self, players: BTreeMap<u32, View>, clock: i64) {
        let mut shared = self.shared.borrow_mut();
        shared.players = players;
        shared.clock = clock;
    }

    pub fn take(&self) -> Vec<Action> {
        std::mem::take(&mut self.shared.borrow_mut().actions)
    }

    fn global(&self, name: &str) -> Option<Function> {
        self.lua.globals().get::<Function>(name).ok()
    }

    fn call<R: mlua::FromLuaMulti>(&self, name: &str, args: impl IntoLuaMulti) -> Option<R> {
        match self.global(name)?.call::<R>(args) {
            Ok(r) => Some(r),
            Err(e) => {
                self.log(format!("[lua] {name} : {e}"));
                None
            }
        }
    }

    pub fn available(&self) -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(self.root.join("resources"))
            .into_iter()
            .flatten()
            .filter_map(|e| e.ok())
            .filter(|e| e.path().is_dir())
            .filter_map(|e| e.file_name().into_string().ok())
            .filter(|n| valid_name(n))
            .collect();
        names.sort();
        names
    }

    pub fn start_all(&mut self) {
        let list = std::fs::read_to_string(self.root.join("resources.txt")).ok().map(|text| {
            text.lines()
                .map(|l| l.split('#').next().unwrap_or("").trim())
                .filter_map(|l| l.strip_prefix("ensure ").or(l.strip_prefix("start ")).or(Some(l)))
                .map(|l| l.trim().to_string())
                .filter(|l| !l.is_empty())
                .collect::<Vec<_>>()
        });
        for name in list.unwrap_or_else(|| self.available()) {
            if let Err(e) = self.start(&name) {
                self.log(format!("[lua] {name} : {e}"));
            }
        }
    }

    pub fn start(&mut self, name: &str) -> Result<(), String> {
        if !valid_name(name) {
            return Err("nom de ressource invalide".into());
        }
        let dir = self.root.join("resources").join(name);
        if !dir.is_dir() {
            return Err("ressource introuvable".into());
        }
        let mut files: Vec<PathBuf> =
            ["config.lua", "shared.lua", "server.lua"].iter().map(|f| dir.join(f)).filter(|p| p.is_file()).collect();
        let mut extra: Vec<PathBuf> = std::fs::read_dir(dir.join("server"))
            .into_iter()
            .flatten()
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.extension().is_some_and(|x| x == "lua"))
            .collect();
        extra.sort();
        files.extend(extra);
        if files.is_empty() {
            return Err("aucun fichier server.lua".into());
        }
        self.stop(name);
        let env: Table = self.call("__env", name).ok_or("environnement impossible")?;
        for file in &files {
            let source = std::fs::read_to_string(file).map_err(|e| e.to_string())?;
            let label = format!("@{name}/{}", file.strip_prefix(&dir).unwrap_or(file).display());
            let chunk = self
                .lua
                .load(source)
                .set_name(label)
                .set_environment(env.clone())
                .into_function()
                .map_err(|e| e.to_string())?;
            self.call::<()>("__run", (name, chunk));
        }
        self.started.push(name.to_string());
        self.event::<()>("onResourceStart", name);
        self.log(format!("[lua] ressource démarrée : {name}"));
        Ok(())
    }

    pub fn stop(&mut self, name: &str) -> bool {
        let Some(at) = self.started.iter().position(|n| n == name) else { return false };
        self.started.remove(at);
        self.call::<()>("__stop", name);
        self.log(format!("[lua] ressource arrêtée : {name}"));
        true
    }

    pub fn event<R: mlua::FromLuaMulti>(&self, name: &str, args: impl IntoLuaMulti) -> Option<R> {
        let f = self.global("TriggerEvent")?;
        let args = match args.into_lua_multi(&self.lua) {
            Ok(a) => a,
            Err(e) => {
                self.log(format!("[lua] {name} : {e}"));
                return None;
            }
        };
        let mut all = mlua::MultiValue::new();
        all.push_back(Value::String(self.lua.create_string(name).ok()?));
        all.extend(args);
        match f.call::<R>(all) {
            Ok(r) => Some(r),
            Err(e) => {
                self.log(format!("[lua] {name} : {e}"));
                None
            }
        }
    }

    pub fn command(&self, source: u32, name: &str, raw: &str) -> bool {
        self.call::<bool>("__command", (source, name, raw)).unwrap_or(false)
    }

    pub fn commands(&self) -> String {
        self.call::<String>("__commands", ()).unwrap_or_default()
    }

    pub fn net(&self, source: u32, name: &str, payload: &str) {
        self.call::<()>("__net", (source, name, payload));
    }

    pub fn pending(&self) -> bool {
        self.call::<bool>("__pending", ()).unwrap_or(false)
    }

    pub fn tick(&self) {
        self.call::<()>("__tick", ());
    }
}
