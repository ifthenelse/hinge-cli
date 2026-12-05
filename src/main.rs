mod api;
mod appium;
mod capture;
mod secrets;
mod session_store;
mod ui;

use anyhow::{Result, bail};
use clap::{Parser, Subcommand};
use serde::Serialize;
use serde_json::{Value, json};
use session_store::{
    Session, clear_session, load_session, parse_import, real_env, save_session, session_path,
};
use std::path::PathBuf;
use ui::{Fmt, Kind};

#[derive(Parser)]
#[command(
    name = "hinge",
    version,
    about = "CLI for your own Hinge account, via its reverse-engineered HTTP API"
)]
struct Cli {
    /// machine-readable output
    #[arg(long, global = true)]
    json: bool,
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// check the Appium server and the connected device
    Doctor,
    /// show your subscription tier
    Tier,
    /// likes, superlikes, snoozes and undos left
    Limits,
    /// manage the saved Hinge session
    Auth {
        #[command(subcommand)]
        cmd: AuthCmd,
    },
    /// print the visible labels on the current screen (use it to learn selectors)
    Inspect,
    /// resolve a secret reference and check it works (value is hidden)
    Secret {
        /// env://, op://, bw://, keychain://, cmd://
        #[arg(value_name = "ref")]
        reference: String,
    },
}

#[derive(Subcommand)]
enum AuthCmd {
    /// import a session from tools/hinge_token.py, a HAR export or a pasted curl command
    Import {
        file: PathBuf,
        /// keep the source file
        #[arg(long)]
        keep: bool,
    },
    /// walk you through capturing a session from your own phone (no separate tools to run by hand)
    Capture,
    /// check that the saved session works
    Status,
    /// delete the saved session
    Logout,
}

fn out<T: Serialize>(json: bool, data: &T, text: String) -> Result<()> {
    println!(
        "{}",
        if json {
            serde_json::to_string(data)?
        } else {
            text
        }
    );
    Ok(())
}

fn show(v: &Value) -> String {
    v.as_str().map_or_else(|| v.to_string(), String::from)
}

/// The call `auth status` makes: proves the saved session is accepted.
async fn check_session() -> Result<()> {
    check(&load_session()?).await
}

async fn check(s: &Session) -> Result<()> {
    api::call(&api::client()?, api::BASE, "/store/v2/account", s).await?;
    Ok(())
}

fn is_expired(e: &anyhow::Error) -> bool {
    e.to_string().starts_with("Session expired")
}

async fn run(cli: Cli) -> Result<()> {
    let j = cli.json;
    match cli.cmd {
        Cmd::Doctor => {
            let c = appium::config_from_env(&real_env)?;
            let code = appium::status(&c).await?;
            let ok = (200..300).contains(&code);
            let udid = c.udid.as_deref().unwrap_or("(first available)");
            out(
                j,
                &json!({ "appium": ok, "udid": c.udid }),
                format!(
                    "Appium {} at {}; device: {udid}",
                    if ok {
                        "OK".into()
                    } else {
                        format!("HTTP {code}")
                    },
                    c.server
                ),
            )
        }
        Cmd::Tier => {
            let account = api::call(
                &api::client()?,
                api::BASE,
                "/store/v2/account",
                &load_session()?,
            )
            .await?;
            let t = api::describe_tier(&account);
            let text = match t.tier {
                None => "free".to_string(),
                Some(n) => format!(
                    "{} (tier {n}){}",
                    t.name,
                    t.end
                        .as_ref()
                        .map(|e| format!(", ends {e}"))
                        .unwrap_or_default()
                ),
            };
            out(j, &t, text)
        }
        Cmd::Limits => {
            let l = api::call(&api::client()?, api::BASE, "/likelimit", &load_session()?).await?;
            let text = l
                .as_object()
                .map(|o| {
                    o.iter()
                        .map(|(k, v)| format!("{k}: {}", show(v)))
                        .collect::<Vec<_>>()
                        .join(", ")
                })
                .unwrap_or_default();
            out(j, &l, text)
        }
        Cmd::Auth {
            cmd: AuthCmd::Import { file, keep },
        } => {
            let path = session_path(&real_env, std::env::consts::OS);
            // `auth capture` already saved here; importing that file must not delete it
            let same = std::fs::canonicalize(&file).ok() == std::fs::canonicalize(&path).ok();
            let incoming = parse_import(&std::fs::read_to_string(&file)?)?;
            if !same {
                if let Err(e) = check(&incoming).await {
                    bail!(
                        "{}",
                        if is_expired(&e) {
                            "The session in this file is expired or rejected, so it was not imported. Capture a new one with `hinge auth capture`.".to_string()
                        } else {
                            format!(
                                "Could not verify the session in this file ({e}); not imported."
                            )
                        }
                    );
                }
                if let Ok(saved) = load_session() {
                    match check(&saved).await {
                        Ok(()) => bail!(
                            "A working session is already saved; not importing. Run `hinge auth logout` first to replace it."
                        ),
                        Err(e) if is_expired(&e) => eprintln!(
                            "{}",
                            ui::line(
                                Kind::Warn,
                                "the saved session has expired, replacing it",
                                Fmt::stderr()
                            )
                        ),
                        Err(e) => bail!(
                            "Could not check the saved session ({e}); not importing. Try again, or run `hinge auth logout` first."
                        ),
                    }
                }
            }
            save_session(&incoming, &path)?;
            if !keep && !same {
                std::fs::remove_file(&file)?;
            }
            out(
                j,
                &json!({ "ok": true }),
                format!(
                    "session saved to {}{}",
                    path.display(),
                    if keep || same {
                        ""
                    } else {
                        "; source file deleted"
                    }
                ),
            )
        }
        Cmd::Auth {
            cmd: AuthCmd::Status,
        } => {
            check_session().await?;
            out(
                j,
                &json!({ "ok": true }),
                ui::line(Kind::Ok, "session OK", Fmt::stdout()),
            )
        }
        Cmd::Auth {
            cmd: AuthCmd::Capture,
        } => {
            let path = capture::run(j)?;
            let f = Fmt::stdout();
            let mut text = ui::line(
                Kind::Ok,
                &format!("session captured and saved to {}", path.display()),
                f,
            );
            if !j {
                // Same call as `auth status`; a failure keeps the saved file.
                match check_session().await {
                    Ok(()) => text.push_str(&format!(
                        "\n{}",
                        ui::line(Kind::Ok, "session works (checked with the account endpoint)", f)
                    )),
                    Err(e) => text.push_str(&format!(
                        "\n{}\n{}",
                        ui::line(
                            Kind::Err,
                            &format!("the captured session did not pass the check: {e}"),
                            f
                        ),
                        ui::line(
                            Kind::Warn,
                            "the session file was kept; run `hinge auth status` to check it again, or capture again",
                            f
                        )
                    )),
                }
                text.push_str(&format!("\n{}", capture::done_notes(f)));
            }
            out(j, &json!({ "ok": true }), text)
        }
        Cmd::Auth {
            cmd: AuthCmd::Logout,
        } => {
            let path = session_path(&real_env, std::env::consts::OS);
            let had = path.exists();
            clear_session(&path)?;
            let f = Fmt::stdout();
            out(
                j,
                &json!({ "ok": true }),
                if had {
                    ui::line(Kind::Ok, "signed out, saved session deleted", f)
                } else {
                    ui::line(Kind::Warn, "nothing to delete, you were not signed in", f)
                },
            )
        }
        Cmd::Inspect => {
            let d = appium::connect(&appium::config_from_env(&real_env)?).await?;
            let labels = d.visible_labels().await;
            d.close().await.ok(); // always release the Appium session, even when reading labels failed
            let labels = labels?;
            out(j, &json!({ "labels": labels }), labels.join("\n"))
        }
        Cmd::Secret { reference } => {
            let v = secrets::resolve_secret(
                &reference,
                &secrets::default_runner,
                std::env::consts::OS,
                &real_env,
            )?;
            out(
                j,
                &json!({ "ok": true, "length": v.chars().count() }),
                format!("resolved ({} chars)", v.chars().count()),
            )
        }
    }
}

#[tokio::main]
async fn main() {
    let cli = Cli::parse();
    let json = cli.json;
    if let Err(e) = run(cli).await {
        if json {
            eprintln!("error: {e}");
        } else {
            eprintln!("{}", ui::line(Kind::Err, &e.to_string(), Fmt::stderr()));
        }
        std::process::exit(1);
    }
}
