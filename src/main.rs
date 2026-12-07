//! sigmaos-website — SigmaOS static site builder CLI
#![forbid(unsafe_code)]
//! Backed by `sigmaos_website::Site`. Persists to
//! `$XDG_STATE_HOME/sigmaos/site.json`.

use sigmaos_website::{Page, Site};
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::exit;

fn state_path() -> PathBuf {
    let base = env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            let mut p = env::var_os("HOME")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("/tmp"));
            p.push(".local/state");
            p
        });
    base.join("sigmaos/site.json")
}

fn load() -> Site {
    let path = state_path();
    if path.exists() {
        if let Ok(text) = fs::read_to_string(&path) {
            if let Ok(s) = Site::from_json(&text) {
                return s;
            }
        }
    }
    Site::new("sigmaos")
}

fn save(s: &Site) -> Result<(), String> {
    let path = state_path();
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
    }
    fs::write(&path, s.to_json().map_err(|e| e.to_string())?)
        .map_err(|e| format!("cannot write {}: {e}", path.display()))
}

fn usage() -> ! {
    eprintln!("usage: sigmaos-website <command> [args]");
    eprintln!("commands:");
    eprintln!("  add <route> <title> [--body <text>] [--file <path>]");
    eprintln!("  remove <route>");
    eprintln!("  list");
    eprintln!("  get <route>");
    eprintln!("  render <route> [out.html]   render page to file or stdout");
    eprintln!("  index [out.html]            render index page");
    eprintln!("  name <site-name>");
    eprintln!("  path");
    exit(2);
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        usage();
    }
    let result: Result<(), String> = (|| {
        match args[0].as_str() {
            "add" => {
                if args.len() < 3 {
                    return Err(
                        "usage: sigmaos-website add <route> <title> [--body <text>|--file <path>]"
                            .into(),
                    );
                }
                let mut body = String::new();
                let mut i = 3;
                while i < args.len() {
                    match args[i].as_str() {
                        "--body" if i + 1 < args.len() => {
                            body = args[i + 1].clone();
                            i += 2;
                        }
                        "--file" if i + 1 < args.len() => {
                            body = fs::read_to_string(&args[i + 1])
                                .map_err(|e| format!("cannot read {}: {e}", args[i + 1]))?;
                            i += 2;
                        }
                        other => return Err(format!("unknown flag: {other}")),
                    }
                }
                let page = Page::new(&args[1], &args[2], body).map_err(|e| e.to_string())?;
                let mut s = load();
                s.add(page).map_err(|e| e.to_string())?;
                save(&s)?;
                println!("page '{}' added", args[1]);
            }
            "remove" => {
                if args.len() != 2 {
                    return Err("usage: sigmaos-website remove <route>".into());
                }
                let mut s = load();
                s.remove(&args[1]).map_err(|e| e.to_string())?;
                save(&s)?;
                println!("page '{}' removed", args[1]);
            }
            "list" => {
                let s = load();
                for r in s.routes() {
                    let p = s.get(r).map_err(|e| e.to_string())?;
                    println!("{:<20} {}", r, p.title);
                }
            }
            "get" => {
                if args.len() != 2 {
                    return Err("usage: sigmaos-website get <route>".into());
                }
                let p = load().get(&args[1]).map_err(|e| e.to_string())?.clone();
                println!("route: {}", p.route);
                println!("title: {}", p.title);
                println!("body: {}", p.body);
            }
            "render" => {
                if args.len() < 2 {
                    return Err("usage: sigmaos-website render <route> [out.html]".into());
                }
                let html = load().render_page(&args[1]).map_err(|e| e.to_string())?;
                match args.get(2) {
                    Some(out) => {
                        fs::write(out, html).map_err(|e| format!("cannot write {out}: {e}"))?;
                        println!("wrote {out}");
                    }
                    None => print!("{html}"),
                }
            }
            "index" => {
                let html = load().render_index();
                match args.get(1) {
                    Some(out) => {
                        fs::write(out, html).map_err(|e| format!("cannot write {out}: {e}"))?;
                        println!("wrote {out}");
                    }
                    None => print!("{html}"),
                }
            }
            "name" => {
                if args.len() != 2 {
                    return Err("usage: sigmaos-website name <site-name>".into());
                }
                let mut s = load();
                // Site::new is the only name setter; rebuild via json round-trip
                let mut json: serde_json::Value =
                    serde_json::from_str(&s.to_json().map_err(|e| e.to_string())?)
                        .map_err(|e| e.to_string())?;
                json["name"] = serde_json::Value::String(args[1].clone());
                s = Site::from_json(&json.to_string()).map_err(|e| e.to_string())?;
                save(&s)?;
                println!("site name -> {}", args[1]);
            }
            "path" => println!("{}", state_path().display()),
            other => return Err(format!("unknown command: {other}")),
        }
        Ok(())
    })();
    match result {
        Ok(()) => {}
        Err(e) => {
            eprintln!("sigmaos-website: {e}");
            if e.starts_with("unknown command") {
                usage();
            }
            exit(1);
        }
    }
}
