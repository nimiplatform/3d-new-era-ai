//! `newera` — one program, every mode.
//!
//! - `newera`          opens the editor with the HTTP + MCP server built in
//! - `newera serve`    runs only the HTTP + MCP server (headless)
//! - `newera mcp`      speaks MCP over stdio, for clients that spawn processes
//! - `newera agent`    runs the built-in AI assistant on a project, reporting its cost
//!
//! Two binaries share it: `newera` for the terminal and `newera-gui`, which
//! on Windows opens without a console window behind the editor.

mod agent;
mod bridge;
mod demo;

use std::net::SocketAddr;

use anyhow::Context;
use clap::{Parser, Subcommand};
use newera_core::{Document, Home, SharedDocument};
use tokio_util::sync::CancellationToken;
use tracing_subscriber::Layer as _;
use tracing_subscriber::layer::SubscriberExt as _;
use tracing_subscriber::util::SubscriberInitExt as _;

#[derive(Debug, Parser)]
#[command(
    name = "newera",
    version,
    about = "3D New Era AI — home design with a built-in MCP server"
)]
struct Cli {
    #[command(subcommand)]
    command: Option<Mode>,

    /// Address for the HTTP + MCP server.
    #[arg(long, global = true, env = "NEWERA_ADDR", default_value_t = newera_server::DEFAULT_ADDR)]
    addr: SocketAddr,
    /// Token required by the HTTP + MCP server; needed to listen beyond loopback.
    #[arg(long, global = true, env = "NEWERA_TOKEN")]
    token: Option<String>,

    /// Start with a sample house instead of an empty project.
    #[arg(long, global = true)]
    demo: bool,

    /// Project file (.newera) to open.
    #[arg(global = true)]
    file: Option<std::path::PathBuf>,
}

#[derive(Debug, Subcommand)]
enum Mode {
    /// Open the desktop editor (default).
    Gui {
        /// Do not start the embedded HTTP + MCP server.
        #[arg(long)]
        no_server: bool,
    },
    /// Run only the HTTP + MCP server, without a window.
    Serve,
    /// Serve MCP over stdin/stdout. With the editor (or `newera serve`)
    /// already open on this machine, the agent edits the plan on screen;
    /// otherwise, or with `--standalone`, a project of its own.
    Mcp {
        /// Never attach to an open window.
        #[arg(long)]
        standalone: bool,
    },
    /// Run the built-in AI assistant once on a project (`--project`, or an
    /// empty one): progress on stderr, usage and cost as JSON on stdout.
    /// Needs `ANTHROPIC_API_KEY`.
    Agent(agent::AgentArgs),
    /// Crash reports and usage notes: `status`, `on`, `off`, or `test` to send
    /// one event and print its id.
    Telemetry {
        #[arg(default_value = "status")]
        action: String,
    },
}

/// Parses the command line and runs the chosen mode.
pub fn run() -> anyhow::Result<()> {
    let cli = Cli::parse();
    let mode = cli.command.unwrap_or(Mode::Gui { no_server: false });

    // Crash reports first, so a failure opening the project is reported too.
    // Kept to the end of `run`: dropping it sends what is pending.
    let mode_name = match mode {
        Mode::Gui { .. } => "gui",
        Mode::Serve => "serve",
        Mode::Mcp { .. } => "mcp",
        Mode::Agent(_) => "agent",
        Mode::Telemetry { .. } => "cli",
    };
    let _telemetry = newera_telemetry::init(mode_name);
    // How many people opened it, and on what. One ping, in the background,
    // behind the same switch as the crash reports; `newera telemetry` itself
    // is the switch and is not counted as using the app, nor is the
    // assistant's lab run.
    if !matches!(mode, Mode::Telemetry { .. } | Mode::Agent(_)) {
        newera_telemetry::analytics::opened(mode_name);
    }

    // stdout belongs to the protocol in stdio mode, so logs always go to stderr.
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::fmt::layer()
                .with_writer(std::io::stderr)
                .with_filter(
                    tracing_subscriber::EnvFilter::try_from_env("NEWERA_LOG").unwrap_or_else(
                        |_| {
                            "info,wgpu_core=warn,wgpu_hal=warn,naga=warn,rmcp=warn,egui_wgpu=warn"
                                .into()
                        },
                    ),
                ),
        )
        .with(
            newera_telemetry::layer().with_filter(
                tracing_subscriber::filter::Targets::new()
                    .with_default(tracing::Level::INFO)
                    .with_target("wgpu_core", tracing::Level::ERROR)
                    .with_target("wgpu_hal", tracing::Level::ERROR)
                    .with_target("naga", tracing::Level::ERROR)
                    .with_target("rmcp", tracing::Level::WARN),
            ),
        )
        .init();

    if let Mode::Telemetry { action } = &mode {
        return telemetry(action);
    }

    // A file or the sample house means a project of its own: attaching to
    // the window would silently ignore it.
    if let Mode::Mcp { standalone: false } = mode
        && !cli.demo
        && cli.file.is_none()
        && let Some(window) = bridge::window(cli.addr, cli.token.as_deref())
    {
        tracing::info!("attached to the open window at {}", cli.addr);
        return bridge::run(&window);
    }

    let mut document = Document::new(if cli.demo {
        demo::sample_home()
    } else {
        Home::default()
    });
    // The assistant names its project with --project; the plain file works too.
    let file = match &mode {
        Mode::Agent(args) => args.project.clone().or(cli.file),
        _ => cli.file,
    };
    if let Some(path) = &file {
        let opened = newera_sh3d::open_file(&mut document, path)
            .map_err(anyhow::Error::msg)
            .with_context(|| format!("cannot open {}", path.display()))?;
        for warning in opened.warnings {
            tracing::warn!("import: {warning}");
        }
    }
    let document = SharedDocument::new(document);

    match mode {
        Mode::Gui { no_server } => run_gui(document, cli.addr, cli.token.as_deref(), no_server),
        Mode::Serve => runtime()?.block_on(serve_until_ctrl_c(document, cli.addr, cli.token)),
        Mode::Mcp { .. } => runtime()?
            .block_on(newera_mcp::serve_stdio(document))
            .context("MCP stdio server failed"),
        Mode::Agent(args) => agent::run(&document, &args),
        Mode::Telemetry { .. } => unreachable!("answered above"),
    }
}

/// `newera telemetry …`: see and change the switch, or prove it reports.
fn telemetry(action: &str) -> anyhow::Result<()> {
    match action {
        "on" | "off" => {
            newera_telemetry::set_enabled(action == "on")
                .context("cannot save the telemetry setting")?;
        }
        "test" => {
            anyhow::ensure!(
                newera_telemetry::available(),
                "this build has no Sentry DSN (NEWERA_SENTRY_DSN at build time)"
            );
            anyhow::ensure!(
                newera_telemetry::enabled(),
                "telemetry is off (newera telemetry on)"
            );
            let id = newera_telemetry::test_event();
            println!("sent test event {id}");
            return Ok(());
        }
        "status" => {}
        other => anyhow::bail!("telemetry: status, on, off or test (not {other})"),
    }
    println!(
        "telemetry {} (this build {} report)",
        if newera_telemetry::enabled() {
            "on"
        } else {
            "off"
        },
        if newera_telemetry::available() {
            "can"
        } else {
            "cannot"
        },
    );
    Ok(())
}

fn runtime() -> anyhow::Result<tokio::runtime::Runtime> {
    tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .context("failed to start async runtime")
}

async fn serve_until_ctrl_c(
    document: SharedDocument,
    addr: SocketAddr,
    token: Option<String>,
) -> anyhow::Result<()> {
    let shutdown = CancellationToken::new();
    let trigger = shutdown.clone();
    tokio::spawn(async move {
        let _ = tokio::signal::ctrl_c().await;
        trigger.cancel();
    });
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .with_context(|| format!("cannot bind {addr}"))?;
    newera_server::serve_listener_with(
        document,
        listener,
        shutdown,
        newera_server::ServerOptions {
            token,
            ..Default::default()
        },
    )
    .await
    .with_context(|| format!("HTTP server failed on {addr}"))
}

/// The window owns the main thread (required on macOS); the server runs on a
/// background runtime sharing the same document.
fn run_gui(
    document: SharedDocument,
    addr: SocketAddr,
    token: Option<&str>,
    no_server: bool,
) -> anyhow::Result<()> {
    let shutdown = CancellationToken::new();
    let mut server_thread = None;
    let mut mcp_url = None;

    if !no_server {
        let runtime = runtime()?;
        // Bind before opening the window so a busy port fails loudly.
        let listener = bind_after_reopen(&runtime, addr)
            .with_context(|| format!("cannot bind {addr}; use --addr or --no-server"))?;
        let local = listener.local_addr()?;
        if !local.ip().is_loopback() && token.is_none() {
            anyhow::bail!("{local} is reachable from the network: set --token or NEWERA_TOKEN");
        }
        mcp_url = Some(format!("http://{local}/mcp"));

        let (doc, token, access) = (document.clone(), shutdown.clone(), token.map(str::to_owned));
        server_thread = Some(std::thread::spawn(move || {
            let options = newera_server::ServerOptions {
                token: access,
                ..Default::default()
            };
            if let Err(err) = runtime.block_on(newera_server::serve_listener_with(
                doc, listener, token, options,
            )) {
                tracing::error!("HTTP server stopped: {err}");
            }
        }));
    }

    // A window that closes on its GPU unwinds out of here; the server is
    // stopped either way before the editor opens again on the same port.
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        newera_app::run(
            document,
            newera_app::AppOptions {
                mcp_url,
                open: None,
            },
        )
    }));

    shutdown.cancel();
    if let Some(thread) = server_thread {
        let _ = thread.join();
    }
    if newera_app::after_window(&result) {
        return Ok(());
    }
    match result {
        Ok(result) => result.map_err(|err| anyhow::anyhow!("editor failed: {err}")),
        Err(panic) => std::panic::resume_unwind(panic),
    }
}

/// Binds the MCP port. An editor that opened itself again after its GPU
/// failed may find the port still held by the one it replaces, which is
/// closing: it waits a few seconds for it before giving up.
fn bind_after_reopen(
    runtime: &tokio::runtime::Runtime,
    addr: SocketAddr,
) -> std::io::Result<tokio::net::TcpListener> {
    let reopened = std::env::var_os("NEWERA_GPU_REOPENS").is_some();
    let mut tries = 0;
    loop {
        match runtime.block_on(tokio::net::TcpListener::bind(addr)) {
            Err(err) if reopened && err.kind() == std::io::ErrorKind::AddrInUse && tries < 50 => {
                tries += 1;
                std::thread::sleep(std::time::Duration::from_millis(100));
            }
            other => return other,
        }
    }
}

#[cfg(test)]
mod tests {
    use clap::{CommandFactory as _, Parser as _};

    use super::{Cli, Mode};

    #[test]
    fn the_command_line_is_well_formed() {
        Cli::command().debug_assert();
    }

    /// `newera agent` takes the request first and the rest as flags.
    #[test]
    fn the_agent_reads_its_request_and_flags() {
        let cli = Cli::try_parse_from([
            "newera",
            "agent",
            "um quarto 4 × 5 mobiliado",
            "--model",
            "claude-sonnet-5-5",
            "--effort",
            "medium",
            "--project",
            "casa.newera",
            "--defer-tools",
        ])
        .unwrap();
        let Some(Mode::Agent(args)) = cli.command else {
            panic!("agent: {:?}", cli.command)
        };
        assert_eq!(args.request, "um quarto 4 × 5 mobiliado");
        assert_eq!(
            args.project.as_deref(),
            Some(std::path::Path::new("casa.newera"))
        );
        assert!(Cli::try_parse_from(["newera", "agent", "x", "--effort", "max"]).is_err());
    }
}
