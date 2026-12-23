//! The editor with no window: for an account whose AI calls while no tab is
//! open, the tools run here, on the account's active project.
//!
//! A project lives in the database as the same `.newera` the desktop writes.
//! To work on it, it is unpacked into its own directory under the engine's
//! root, opened like the desktop opens it, and written back after every call
//! that changed it. The root is the only place the process reads files from
//! (`newera_core::vfs::jail`), so no project can name another's files, or the
//! server's.
//!
//! What a server cannot do is refused with a reason, and what means
//! something else here is translated: `file` (new, open, save) works
//! on the account's projects by name, and exports come back as a link.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use newera_core::{Document, SharedDocument};
use serde_json::{Value, json};
use sqlx::PgPool;

use crate::accounts::Plan;
use crate::secret;

/// Tools that run for minutes of CPU: one at a time per account, and no more
/// at once than the machine has cores to spare. Each runs as a job
/// (`jobs.rs`): a call that would outlast the client's minute answers the
/// job's id, and `render_status` gives the result.
const HEAVY: [&str; 4] = ["render_photo", "render_3d", "render_plan", "export"];

/// How long a heavy tool may run, waiting for a slot included, before its
/// work is told to stop.
fn time_limit(name: &str) -> Duration {
    Duration::from_secs(match name {
        "render_photo" | "render_plan" => 60,
        "render_3d" => 120,
        _ => 300,
    })
}

/// The biggest photo the service renders: the machine is shared by every
/// account, and the client stops waiting after a minute. Good and best
/// photos are the desktop app's, on the person's own machine.
const PHOTO_W: u64 = 800;
const PHOTO_H: u64 = 600;
/// Seconds a photo may take here, well inside the client's minute.
const PHOTO_S: f64 = 45.0;

/// How long an export's link works.
const FILE_HOURS: i32 = 24;

/// Renders done off this machine, by a service built on this one (the
/// platform's render workers): good and best photos, videos. It prices,
/// charges and runs them; the engine hands it the project and runs the call
/// as a job, so a render of minutes answers a job id and `render_status`
/// gives the result.
pub trait Remote: Send + Sync + std::fmt::Debug {
    /// Whether it renders this call of `tool` now (a draft photo may stay
    /// here, a good one go there). Off (its switch, its caps), the tool
    /// renders here as before, or is not offered.
    fn renders(&self, tool: &str, args: &Value) -> bool;

    /// Tools it adds to the service's list (as `tools/list` has them), for
    /// what renders only there, such as a video.
    fn tools(&self) -> Vec<Value>;

    /// How long its job for `tool` may run before it is stopped.
    fn time_limit(&self, tool: &str, args: &Value) -> Duration;

    /// Renders, and answers as the tool would (`CallToolResult` as JSON).
    /// Dropped before it ends (the job cancelled or out of time), it owes
    /// the account nothing.
    fn render(
        &self,
        call: RemoteCall,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = anyhow::Result<Value>> + Send>>;

    /// Whether it answers `tool` at once, with no project and no job: a
    /// read of the account (what is left of it, say). Only for tools it adds
    /// itself ([`Remote::tools`]): the engine never hands it one of the
    /// editor's own. None by default.
    fn answers(&self, _tool: &str) -> bool {
        false
    }

    /// Answers such a tool for `account`, as the tool would.
    fn answer(
        &self,
        _db: PgPool,
        _account: String,
        _tool: String,
        _args: Value,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = anyhow::Result<Value>> + Send>> {
        Box::pin(async { Ok(refused("not answered here")) })
    }
}

/// One render handed to a [`Remote`].
#[derive(Debug, Clone)]
pub struct RemoteCall {
    pub db: PgPool,
    pub public_url: String,
    pub account: String,
    pub plan: Plan,
    pub tool: String,
    pub args: Value,
    /// The active project, as the `.newera` the desktop writes.
    pub project: Vec<u8>,
}

/// A project open for an account.
#[derive(Debug)]
struct Loaded {
    project: String,
    doc: SharedDocument,
    file: PathBuf,
    touched: Mutex<Instant>,
}

/// The engine: the projects open now, and the gate for heavy work.
#[derive(Debug)]
pub struct Engine {
    root: PathBuf,
    loaded: Mutex<HashMap<String, Arc<Loaded>>>,
    gate: Gate,
    jobs: crate::jobs::Jobs,
    remote: std::sync::OnceLock<Arc<dyn Remote>>,
    reads: HashSet<String>,
}

/// One tool call on a loaded project, and what follows it, owned so a job
/// can finish it after the request is gone.
struct Run {
    db: PgPool,
    public_url: String,
    editor_url: String,
    account: String,
    plan: Plan,
    name: String,
    args: Value,
    loaded: Arc<Loaded>,
    export: Option<(PathBuf, String, String)>,
    photo: Option<&'static str>,
    bounded: Option<String>,
}

/// Heavy work: one at a time per account, and no more at once than the
/// machine has slots for.
///
/// An account's turn lasts as long as its work really runs, not as long as
/// someone waits for the answer. A client that gives up (a connector that
/// stops waiting after a minute drops the request) stops the work at its next
/// safe point, and the turn is given back when the work ends, however it
/// ends; before, the turn was given back only after the answer was awaited,
/// so a dropped request kept the account refused until the service restarted.
#[derive(Debug)]
struct Gate {
    slots: Arc<tokio::sync::Semaphore>,
    /// How long work waits for a slot another account holds: with the
    /// photo's own [`PHOTO_S`], the answer still comes within the client's
    /// minute.
    wait: Duration,
    /// The accounts with heavy work running: the tool, and the flag that
    /// stops it.
    busy: Busy,
}

type Busy = Arc<Mutex<HashMap<String, (String, Arc<AtomicBool>)>>>;

/// Why heavy work did not run.
#[derive(Debug, PartialEq, Eq)]
enum NotRun {
    /// The account has heavy work running already.
    Busy,
    /// Other accounts held every slot for longer than [`Gate::wait`].
    Full,
}

/// How long heavy work waits for a slot on the service.
const SLOT_WAIT: Duration = Duration::from_secs(10);

/// An account's turn, given back when dropped.
struct Turn {
    busy: Busy,
    account: String,
}

impl Drop for Turn {
    fn drop(&mut self) {
        self.busy
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .remove(&self.account);
    }
}

/// Stops the work when whoever waits for it goes away.
struct StopOnDrop(Arc<AtomicBool>);

impl Drop for StopOnDrop {
    fn drop(&mut self) {
        self.0.store(true, Ordering::SeqCst);
    }
}

/// What the work asks to know whether to stop.
struct Stop(Arc<AtomicBool>);

impl newera_core::progress::Watcher for Stop {
    fn step(&self, _: &str, _: u64, _: u64) {}
    fn cancelled(&self) -> bool {
        self.0.load(Ordering::SeqCst)
    }
}

impl Gate {
    fn new(slots: usize, wait: Duration) -> Self {
        Self {
            slots: Arc::new(tokio::sync::Semaphore::new(slots.max(1))),
            wait,
            busy: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    /// Stops the account's photo; whether one was running. Other heavy work
    /// (an export) has no point to stop at, and is left to finish.
    fn stop(&self, account: &str) -> bool {
        self.busy
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .get(account)
            .filter(|(tool, _)| tool == "render_photo")
            .is_some_and(|(_, stop)| {
                stop.store(true, Ordering::SeqCst);
                true
            })
    }

    /// Runs `work`, the account's `tool`, as its heavy work.
    async fn run<T: Send + 'static>(
        &self,
        account: &str,
        tool: &str,
        work: impl FnOnce() -> T + Send + 'static,
    ) -> anyhow::Result<Result<T, NotRun>> {
        let stop = Arc::new(AtomicBool::new(false));
        {
            let mut busy = self
                .busy
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            if busy.contains_key(account) {
                return Ok(Err(NotRun::Busy));
            }
            busy.insert(account.to_owned(), (tool.to_owned(), stop.clone()));
        }
        let turn = Turn {
            busy: self.busy.clone(),
            account: account.to_owned(),
        };
        let _stop_on_drop = StopOnDrop(stop.clone());
        let Ok(permit) = tokio::time::timeout(self.wait, self.slots.clone().acquire_owned()).await
        else {
            return Ok(Err(NotRun::Full));
        };
        let permit = permit?;
        let ran = tokio::task::spawn_blocking(move || {
            let (_turn, _permit) = (turn, permit);
            let watcher: Arc<dyn newera_core::progress::Watcher> = Arc::new(Stop(stop));
            newera_core::progress::watched(&watcher, work)
        })
        .await?;
        Ok(Ok(ran))
    }
}

/// A tool's answer, as the protocol has it (`CallToolResult` as JSON).
fn said(text: impl Into<String>) -> Value {
    json!({"content": [{"type": "text", "text": text.into()}], "isError": false})
}

fn refused(text: impl Into<String>) -> Value {
    json!({"content": [{"type": "text", "text": text.into()}], "isError": true})
}

impl Engine {
    /// An engine working in the asset cache (`$XDG_CACHE_HOME/3d-new-era-ai`),
    /// which becomes the only place this process reads files from: projects
    /// are unpacked there, and so are the bundles and top views the editor
    /// caches.
    ///
    /// # Errors
    ///
    /// When the directory cannot be made.
    pub fn new() -> anyhow::Result<Self> {
        let cache = newera_core::cache_dir();
        std::fs::create_dir_all(cache.join("cloud-projects"))?;
        std::fs::create_dir_all(cache.join("cloud-exports"))?;
        let root = cache.canonicalize()?;
        newera_core::vfs::jail(&root);
        let reads = newera_mcp::tools()
            .into_iter()
            .filter(|t| t.annotations.as_ref().and_then(|a| a.read_only_hint) == Some(true))
            .map(|t| t.name.to_string())
            .collect();
        let cores = std::thread::available_parallelism().map_or(2, std::num::NonZero::get);
        Ok(Self {
            root,
            loaded: Mutex::new(HashMap::new()),
            gate: Gate::new(cores.saturating_sub(1), SLOT_WAIT),
            jobs: crate::jobs::Jobs::default(),
            remote: std::sync::OnceLock::new(),
            reads,
        })
    }

    /// Lets go of the account's open project: the next call opens it again
    /// from the database. A tab that wrote the project there has the newer
    /// copy, and the one held here would write the older one back.
    ///
    /// # Panics
    ///
    /// When another thread panicked while holding the open projects.
    pub fn forget(&self, account: &str) {
        self.loaded.lock().expect("loaded").remove(account);
    }

    /// Hands renders to `remote` from now on; set once, at start.
    pub fn set_remote(&self, remote: Arc<dyn Remote>) {
        let _ = self.remote.set(remote);
    }

    /// The renderer elsewhere, when it renders this call now.
    fn remote_for(&self, tool: &str, args: &Value) -> Option<&Arc<dyn Remote>> {
        self.remote.get().filter(|r| r.renders(tool, args))
    }

    /// Whether `tool` is the remote renderer's: always the service's own,
    /// never the open editor tab's.
    #[must_use]
    pub fn remote_only(&self, tool: &str) -> bool {
        let remote = self.remote.get();
        (self.remote_for(tool, &Value::Null).is_some() || remote.is_some_and(|r| r.answers(tool)))
            && !newera_mcp::tools().iter().any(|t| t.name == tool)
    }

    /// The tools the remote renderer adds to the list.
    #[must_use]
    pub fn remote_tools(&self) -> Vec<Value> {
        self.remote.get().map(|r| r.tools()).unwrap_or_default()
    }

    /// Forgets projects nobody touched for a while; they are saved already.
    ///
    /// # Panics
    ///
    /// If another thread panicked while holding the open projects.
    pub fn sweep(&self, idle: Duration) {
        let mut loaded = self.loaded.lock().expect("loaded");
        loaded.retain(|_, l| l.touched.lock().expect("touched").elapsed() < idle);
        drop(loaded);
        self.jobs.sweep();
    }

    /// Runs one tool for an account, on its active project.
    ///
    /// # Errors
    ///
    /// When the database fails; a tool that refuses answers `Ok` with
    /// `isError`, as the protocol wants.
    ///
    /// # Panics
    ///
    /// If another thread panicked while holding the engine's state.
    #[allow(clippy::too_many_arguments, reason = "each is one fact about the call")]
    pub async fn call(
        self: &Arc<Self>,
        db: &PgPool,
        public_url: &str,
        editor_url: &str,
        account: &str,
        plan: &Plan,
        name: &str,
        args: Value,
    ) -> anyhow::Result<Value> {
        match name {
            "projects" => return self.list(db, account, plan).await,
            "render_status" => {
                return Ok(self
                    .jobs
                    .status(account, args["job"].as_str(), args["cancel"] == true));
            }
            "file" if args["action"] == "new" => {
                return self.create(db, account, plan, args["name"].as_str()).await;
            }
            "file" if args["action"] == "open" => {
                let Some(wanted) = args["path"].as_str() else {
                    return Ok(refused(
                        "file action=open: path is the name of one of your projects (projects lists them)",
                    ));
                };
                return self.open(db, account, wanted).await;
            }
            "file" if args["action"] == "save" => {
                return self.keep(db, account, plan, args["path"].as_str()).await;
            }
            "file" => return Ok(refused("file: action is new, open or save")),
            // Stopping is never refused for being busy: it is what busy is for.
            "render_photo" if args["cancel"] == true => {
                return Ok(said(if self.gate.stop(account) {
                    "cancelled: the render running stops at its next row; nothing in the project changed"
                } else {
                    "no render is running"
                }));
            }
            _ => {}
        }
        if let Some(remote) = self.remote.get().filter(|_| self.remote_only(name))
            && remote.answers(name)
        {
            return remote
                .answer(db.clone(), account.to_owned(), name.to_owned(), args)
                .await;
        }
        if let Some(remote) = self.remote_for(name, &args)
            && args["cancel"] != true
            && args["estimate"] != true
        {
            let remote = remote.clone();
            return self
                .remote(db, public_url, account, plan, name, args, remote)
                .await;
        }
        let mut args = args;
        let bounded = if name == "render_photo" {
            bound_photo(&mut args)
        } else {
            None
        };
        // A photo counts against the plan by the quality asked for.
        let photo = (name == "render_photo").then(|| {
            if args["quality"].as_str().unwrap_or("draft") == "draft" {
                "draft_render"
            } else {
                "hq_render"
            }
        });
        if let Some(kind) = photo
            && let Some(why) = self.over_quota(db, account, plan, kind).await?
        {
            return Ok(refused(why));
        }

        let loaded = self.loaded(db, account, plan).await?;
        *loaded.touched.lock().expect("touched") = Instant::now();

        // Files go where the engine says, and come back as a link.
        let export = match name {
            "export" => {
                let asked = args["path"].as_str().unwrap_or("export");
                let ext = Path::new(asked)
                    .extension()
                    .and_then(|e| e.to_str())
                    .map_or_else(
                        || {
                            if args["what"] == "cut_list" {
                                "csv".into()
                            } else {
                                "pdf".into()
                            }
                        },
                        str::to_ascii_lowercase,
                    );
                let file_name = Path::new(asked)
                    .file_name()
                    .and_then(|f| f.to_str())
                    .unwrap_or("export")
                    .to_owned();
                let target = self
                    .root
                    .join("cloud-exports")
                    .join(format!("{}.{ext}", secret::id()));
                args["path"] = json!(target.to_string_lossy());
                Some((target, file_name, ext))
            }
            _ => None,
        };

        let run = Run {
            db: db.clone(),
            public_url: public_url.to_owned(),
            editor_url: editor_url.to_owned(),
            account: account.to_owned(),
            plan: plan.clone(),
            name: name.to_owned(),
            args,
            loaded,
            export,
            photo,
            bounded,
        };
        if !HEAVY.contains(&name) {
            return self.run(run).await;
        }
        if let Some(job) = self.jobs.running_for(account) {
            return Ok(refused(format!(
                "another render is running for this account (job {job}): render_status job={job} gives its result when it ends, and cancel=true stops it"
            )));
        }
        let engine = self.clone();
        Ok(self
            .jobs
            .run(
                account,
                name,
                time_limit(name),
                crate::jobs::WAIT,
                async move { engine.run(run).await },
            )
            .await)
    }

    /// Hands a render to the remote renderer, as a job: the project as it is
    /// now goes with it.
    #[allow(clippy::too_many_arguments, reason = "each is one fact about the call")]
    async fn remote(
        &self,
        db: &PgPool,
        public_url: &str,
        account: &str,
        plan: &Plan,
        name: &str,
        args: Value,
        remote: Arc<dyn Remote>,
    ) -> anyhow::Result<Value> {
        if let Some(job) = self.jobs.running_for(account) {
            return Ok(refused(format!(
                "another render is running for this account (job {job}): render_status job={job} gives its result when it ends, and cancel=true stops it"
            )));
        }
        let loaded = self.loaded(db, account, plan).await?;
        *loaded.touched.lock().expect("touched") = Instant::now();
        let project = {
            let (doc, file) = (loaded.doc.clone(), loaded.file.clone());
            tokio::task::spawn_blocking(move || {
                newera_core::save_project(&doc.read(), &file)?;
                std::fs::read(&file).map_err(newera_core::ProjectError::from)
            })
            .await??
        };
        let limit = remote.time_limit(name, &args);
        let work = remote.render(RemoteCall {
            db: db.clone(),
            public_url: public_url.to_owned(),
            account: account.to_owned(),
            plan: plan.clone(),
            tool: name.to_owned(),
            args,
            project,
        });
        Ok(self
            .jobs
            .run(account, name, limit, crate::jobs::WAIT, work)
            .await)
    }

    /// Runs a tool on the account's project and does what follows: counts a
    /// photo, keeps a change, links an export. Heavy work takes the account's
    /// turn and a slot here.
    async fn run(&self, call: Run) -> anyhow::Result<Value> {
        let Run {
            db,
            public_url,
            editor_url,
            account,
            plan,
            name,
            args,
            loaded,
            export,
            photo,
            bounded,
        } = call;
        let (db, account, name) = (&db, account.as_str(), name.as_str());
        let doc = loaded.doc.clone();
        let tool = name.to_owned();
        // The revision is read where the work starts, after any wait for a
        // slot: an edit saved meanwhile is not taken for one this call made.
        let work = move || {
            let before = doc.read().revision();
            (before, newera_mcp::call(doc, &tool, args))
        };
        let (before, ran) = if HEAVY.contains(&name) {
            match self.gate.run(account, name, work).await? {
                Ok(ran) => ran,
                Err(NotRun::Busy) => {
                    return Ok(refused(
                        "another render is running for this account: wait for it to finish, or stop it with render_photo cancel=true",
                    ));
                }
                Err(NotRun::Full) => {
                    return Ok(refused(
                        "the server is rendering for other accounts now: ask again in a minute, or render on your own machine with the desktop app",
                    ));
                }
            }
        } else {
            tokio::task::spawn_blocking(work).await?
        };
        let result = match ran {
            Ok(result) => serde_json::to_value(result)?,
            Err(why) => refused(why),
        };

        if let Some(kind) = photo
            && result["isError"] != true
        {
            count(db, account, kind).await?;
        }
        let mut result = result;
        if let Some(note) = bounded
            && let Some(content) = result["content"].as_array_mut()
        {
            content.push(json!({"type": "text", "text": note}));
        }
        if !self.reads.contains(name)
            && loaded.doc.read().revision() != before
            && let Some(why) = self.save(db, account, &plan, &loaded).await?
        {
            return Ok(refused(why));
        }
        // "Open in the editor" opens this very project there.
        if name == "show_plan" && result["isError"] != true {
            let file = format!("{public_url}/account/projects/{}", loaded.project);
            result["structuredContent"]["editor"] = json!(format!(
                "{editor_url}?project={}&relay={}",
                crate::login::url_encode(&file),
                crate::login::url_encode(&public_url)
            ));
            return Ok(result);
        }
        if let Some((target, file_name, ext)) = export
            && result["isError"] != true
        {
            let bytes = tokio::fs::read(&target).await.unwrap_or_default();
            let _ = tokio::fs::remove_file(&target).await;
            if bytes.is_empty() {
                return Ok(refused("the export wrote nothing"));
            }
            let url = keep_file(db, &public_url, account, &file_name, &ext, bytes).await?;
            return Ok(said(format!(
                "ok {url} (the link works for {FILE_HOURS} hours)"
            )));
        }
        Ok(result)
    }

    /// Whether a photo of this kind would go over the plan, and what to say
    /// if so: drafts are counted by the day, the rest by the month. A plan
    /// that names no limit for it has none.
    async fn over_quota(
        &self,
        db: &PgPool,
        account: &str,
        plan: &Plan,
        kind: &str,
    ) -> anyhow::Result<Option<String>> {
        let draft = kind == "draft_render";
        let Some(limit) = plan.limits[if draft {
            "draft_renders_per_day"
        } else {
            "hq_renders_per_month"
        }]
        .as_i64() else {
            return Ok(None);
        };
        let used: i64 = sqlx::query_scalar(
            "select coalesce(sum(count), 0)::bigint from usage
             where account_id = $1 and kind = $2
               and day >= case when $3 then current_date else date_trunc('month', now())::date end",
        )
        .bind(account)
        .bind(kind)
        .bind(draft)
        .fetch_one(db)
        .await?;
        Ok((used >= limit).then(|| match (draft, limit) {
            (false, 0) => format!(
                "render_photo at quality good or best is not in the {} plan; quality draft is",
                plan.name
            ),
            (true, _) => format!(
                "the {} plan's {limit} draft photos for today are used up",
                plan.name
            ),
            (false, _) => format!(
                "the {} plan's {limit} good or best photos for this month are used up",
                plan.name
            ),
        }))
    }

    /// The account's projects, and how much of the plan they use.
    async fn list(&self, db: &PgPool, account: &str, plan: &Plan) -> anyhow::Result<Value> {
        let rows: Vec<(String, String, i32, i64, bool)> = sqlx::query_as(
            "select p.id, p.name, p.size, extract(epoch from p.updated_at)::bigint,
                    coalesce(a.project_id = p.id, false)
             from projects p left join active_projects a on a.account_id = p.account_id
             where p.account_id = $1 order by p.updated_at desc",
        )
        .bind(account)
        .fetch_all(db)
        .await?;
        let used: i64 = rows.iter().map(|r| i64::from(r.2)).sum();
        let answer = json!({
            "rows": rows.iter().map(|(id, name, size, at, active)| json!([name, id, size / 1024, at, active])).collect::<Vec<_>>(),
            "columns": ["name", "id", "kb", "updated", "active"],
            "used_kb": used / 1024,
            "limits": plan.limits,
        });
        Ok(said(answer.to_string()))
    }

    /// A new, empty project, made active.
    async fn create(
        &self,
        db: &PgPool,
        account: &str,
        plan: &Plan,
        name: Option<&str>,
    ) -> anyhow::Result<Value> {
        let count: i64 = sqlx::query_scalar("select count(*) from projects where account_id = $1")
            .bind(account)
            .fetch_one(db)
            .await?;
        if let Some(most) = plan.limits["projects"].as_i64()
            && count >= most
        {
            return Ok(refused(format!(
                "the {} plan keeps {most} projects; open one with file action=open, or delete one from the account page",
                plan.name
            )));
        }
        let name = match name.map(clean_name).filter(|n| !n.is_empty()) {
            Some(name) => name,
            None => format!("Projeto {}", count + 1),
        };
        let data = newera_core::to_project_bytes(&Document::default());
        let id = secret::id();
        let made = sqlx::query(
            "insert into projects (id, account_id, name, data, size) values ($1, $2, $3, $4, $5)",
        )
        .bind(&id)
        .bind(account)
        .bind(&name)
        .bind(&data)
        .bind(i32::try_from(data.len()).unwrap_or(i32::MAX))
        .execute(db)
        .await;
        if made.is_err() {
            return Ok(refused(format!("there is a project named {name} already")));
        }
        activate(db, account, &id).await?;
        self.loaded.lock().expect("loaded").remove(account);
        Ok(said(format!("ok new project {name}")))
    }

    /// Saves the active project now, renamed when a name is given.
    async fn keep(
        &self,
        db: &PgPool,
        account: &str,
        plan: &Plan,
        name: Option<&str>,
    ) -> anyhow::Result<Value> {
        let loaded = self.loaded(db, account, plan).await?;
        if let Some(name) = name.map(clean_name).filter(|n| !n.is_empty()) {
            let renamed =
                sqlx::query("update projects set name = $1 where id = $2 and account_id = $3")
                    .bind(&name)
                    .bind(&loaded.project)
                    .bind(account)
                    .execute(db)
                    .await;
            if renamed.is_err() {
                return Ok(refused(format!("there is a project named {name} already")));
            }
        }
        if let Some(why) = self.save(db, account, plan, &loaded).await? {
            return Ok(refused(why));
        }
        let name: String = sqlx::query_scalar("select name from projects where id = $1")
            .bind(&loaded.project)
            .fetch_one(db)
            .await?;
        Ok(said(format!("ok saved {name}")))
    }

    /// Makes a project the active one, by name or id.
    async fn open(&self, db: &PgPool, account: &str, wanted: &str) -> anyhow::Result<Value> {
        let wanted = wanted.trim().trim_end_matches(".newera");
        let found: Option<(String, String)> = sqlx::query_as(
            "select id, name from projects where account_id = $1 and (id = $2 or lower(name) = lower($2))",
        )
        .bind(account)
        .bind(wanted)
        .fetch_optional(db)
        .await?;
        let Some((id, name)) = found else {
            return Ok(refused(format!(
                "no project named {wanted}; projects lists them"
            )));
        };
        activate(db, account, &id).await?;
        self.loaded.lock().expect("loaded").remove(account);
        Ok(said(format!("ok opened {name}")))
    }

    /// The account's active project, open — made first if it has none.
    async fn loaded(&self, db: &PgPool, account: &str, plan: &Plan) -> anyhow::Result<Arc<Loaded>> {
        let active: Option<String> =
            sqlx::query_scalar("select project_id from active_projects where account_id = $1")
                .bind(account)
                .fetch_optional(db)
                .await?;
        if let Some(current) = self.loaded.lock().expect("loaded").get(account)
            && Some(&current.project) == active.as_ref()
        {
            return Ok(current.clone());
        }
        let project = if let Some(project) = active {
            project
        } else {
            self.create(db, account, plan, None).await?;
            sqlx::query_scalar("select project_id from active_projects where account_id = $1")
                .bind(account)
                .fetch_one(db)
                .await?
        };
        let data: Vec<u8> =
            sqlx::query_scalar("select data from projects where id = $1 and account_id = $2")
                .bind(&project)
                .bind(account)
                .fetch_one(db)
                .await?;
        let dir = self.root.join("cloud-projects").join(&project);
        tokio::fs::create_dir_all(&dir).await?;
        let file = dir.join("project.newera");
        tokio::fs::write(&file, &data).await?;
        let opened = {
            let file = file.clone();
            tokio::task::spawn_blocking(move || {
                let mut doc = Document::default();
                newera_sh3d::open_file(&mut doc, &file).map(|_| doc)
            })
            .await?
        };
        let doc = opened.map_err(|why| anyhow::anyhow!("the project would not open: {why}"))?;
        let loaded = Arc::new(Loaded {
            project,
            doc: SharedDocument::new(doc),
            file,
            touched: Mutex::new(Instant::now()),
        });
        self.loaded
            .lock()
            .expect("loaded")
            .insert(account.to_owned(), loaded.clone());
        Ok(loaded)
    }

    /// Writes the project back. `Some(why)` when the plan has no room for it.
    async fn save(
        &self,
        db: &PgPool,
        account: &str,
        plan: &Plan,
        loaded: &Loaded,
    ) -> anyhow::Result<Option<String>> {
        let bytes = {
            let (doc, file) = (loaded.doc.clone(), loaded.file.clone());
            tokio::task::spawn_blocking(move || {
                newera_core::save_project(&doc.read(), &file)?;
                std::fs::read(&file).map_err(newera_core::ProjectError::from)
            })
            .await??
        };
        let others: i64 = sqlx::query_scalar(
            "select coalesce(sum(size), 0)::bigint from projects where account_id = $1 and id <> $2",
        )
        .bind(account)
        .bind(&loaded.project)
        .fetch_one(db)
        .await?;
        let size = i64::try_from(bytes.len()).unwrap_or(i64::MAX);
        if let Some(limit) = plan.limits["storage_mb"]
            .as_i64()
            .map(|mb| mb * 1024 * 1024)
            && others + size > limit
        {
            return Ok(Some(format!(
                "the change is on screen but was not kept: the {} plan stores {} MB and this would take {} MB",
                plan.name,
                limit / 1024 / 1024,
                (others + size) / 1024 / 1024
            )));
        }
        sqlx::query("update projects set data = $1, size = $2, updated_at = now(), revision = revision + 1 where id = $3 and account_id = $4")
            .bind(&bytes)
            .bind(i32::try_from(bytes.len()).unwrap_or(i32::MAX))
            .bind(&loaded.project)
            .bind(account)
            .execute(db)
            .await?;
        Ok(None)
    }
}

async fn count(db: &PgPool, account: &str, kind: &str) -> sqlx::Result<()> {
    sqlx::query(
        "insert into usage (account_id, day, kind, count) values ($1, current_date, $2, 1)
         on conflict (account_id, day, kind) do update set count = usage.count + 1",
    )
    .bind(account)
    .bind(kind)
    .execute(db)
    .await?;
    Ok(())
}

pub(crate) async fn activate(db: &PgPool, account: &str, project: &str) -> sqlx::Result<()> {
    sqlx::query(
        "insert into active_projects (account_id, project_id) values ($1, $2)
         on conflict (account_id) do update set project_id = $2",
    )
    .bind(account)
    .bind(project)
    .execute(db)
    .await?;
    Ok(())
}

/// A project name as people type it, without what would make it a path.
pub(crate) fn clean_name(raw: &str) -> String {
    raw.trim()
        .trim_end_matches(".newera")
        .chars()
        .filter(|c| !c.is_control() && !matches!(c, '/' | '\\'))
        .take(80)
        .collect::<String>()
        .trim()
        .to_owned()
}

/// Keeps a file for a day (an export, a render done elsewhere) and answers
/// its link.
///
/// # Errors
///
/// When the database fails.
pub async fn keep_file(
    db: &PgPool,
    public_url: &str,
    account: &str,
    name: &str,
    ext: &str,
    bytes: Vec<u8>,
) -> sqlx::Result<String> {
    let content_type = match ext {
        "pdf" => "application/pdf",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "avi" => "video/x-msvideo",
        "glb" => "model/gltf-binary",
        "obj" => "text/plain",
        "csv" => "text/csv",
        "dxf" => "application/dxf",
        _ => "application/octet-stream",
    };
    let token = secret::token();
    sqlx::query(
        "insert into files (token_hash, account_id, name, content_type, data, expires_at)
         values ($1, $2, $3, $4, $5, now() + make_interval(hours => $6))",
    )
    .bind(secret::hash(&token))
    .bind(account)
    .bind(clean_name(name))
    .bind(content_type)
    .bind(bytes)
    .bind(FILE_HOURS)
    .execute(db)
    .await?;
    Ok(format!("{public_url}/files/{token}"))
}

/// Brings a photo within what the service renders: draft, at most
/// [`PHOTO_W`] × [`PHOTO_H`] (the shape kept) and [`PHOTO_S`] seconds. What
/// to tell the caller when anything was lowered, `None` when nothing was.
fn bound_photo(args: &mut Value) -> Option<String> {
    if args["cancel"] == true || args["estimate"] == true {
        return None;
    }
    if !args.is_object() {
        *args = json!({});
    }
    let mut lowered = Vec::new();
    if let Some(quality) = args["quality"].as_str()
        && quality != "draft"
    {
        lowered.push(format!("quality {quality} to draft"));
    }
    args["quality"] = json!("draft");
    let (w, h) = (
        args["w"].as_u64().unwrap_or(480).max(1),
        args["h"].as_u64().unwrap_or(360).max(1),
    );
    if w > PHOTO_W || h > PHOTO_H {
        // The largest size of the same shape that fits.
        let (fw, fh) = if w * PHOTO_H > h * PHOTO_W {
            (PHOTO_W, (h * PHOTO_W / w).max(64))
        } else {
            ((w * PHOTO_H / h).max(64), PHOTO_H)
        };
        args["w"] = json!(fw);
        args["h"] = json!(fh);
        lowered.push(format!("{w}×{h} to {fw}×{fh}"));
    }
    let seconds = args["max_s"].as_f64().filter(|s| *s > 0.0 && *s < PHOTO_S);
    args["max_s"] = json!(seconds.unwrap_or(PHOTO_S));
    (!lowered.is_empty()).then(|| {
        format!(
            "the hosted service renders draft photos up to {PHOTO_W}×{PHOTO_H} in {PHOTO_S} s, so this one went from {}; for good or best photos at any size, use the desktop app, which renders on your own machine: https://github.com/3dneweraai/3d-new-era-ai/releases/latest",
            lowered.join(" and ")
        )
    })
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::time::Duration;

    use super::{Gate, NotRun};

    /// Heavy work that runs until it is told to stop, or gives up after a
    /// while so a broken stop fails the test instead of hanging it.
    fn until_stopped() -> &'static str {
        for _ in 0..2000 {
            if newera_core::progress::cancelled() {
                return "stopped";
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        "never stopped"
    }

    fn gate(slots: usize) -> Gate {
        Gate::new(slots, Duration::from_secs(5))
    }

    /// Waits for the account to have heavy work running.
    async fn running(gate: &Gate, account: &str) {
        for _ in 0..500 {
            if gate.busy.lock().unwrap().contains_key(account) {
                return;
            }
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
        panic!("{account} never started");
    }

    /// A connector stops waiting after a minute and drops the request: the
    /// render stops, and the account may render again. Before, the account
    /// stayed refused with "another render is running" until a restart.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn a_request_given_up_on_gives_the_account_its_turn_back() {
        let gate = gate(1);
        let waited = tokio::time::timeout(
            Duration::from_millis(100),
            gate.run("a", "render_photo", until_stopped),
        )
        .await;
        assert!(waited.is_err(), "the work must outlast the wait");
        let again = tokio::time::timeout(Duration::from_secs(5), async {
            loop {
                if let Ok(ran) = gate.run("a", "render_photo", || 1).await.unwrap() {
                    return ran;
                }
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        })
        .await;
        assert_eq!(again.expect("the account must get its turn back"), 1);
    }

    /// `render_photo cancel=true` stops the account's own render, which is
    /// exactly when the account is busy.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn cancel_stops_the_render_of_its_own_account() {
        let gate = Arc::new(gate(2));
        let g = gate.clone();
        let render =
            tokio::spawn(async move { g.run("a", "render_photo", until_stopped).await.unwrap() });
        running(&gate, "a").await;
        assert_eq!(
            gate.run("a", "render_photo", || 0).await.unwrap(),
            Err(NotRun::Busy),
            "one at a time"
        );
        assert!(!gate.stop("b"), "b has nothing running");
        assert!(gate.stop("a"));
        let ran = tokio::time::timeout(Duration::from_secs(5), render).await;
        assert_eq!(ran.expect("the render must stop").unwrap(), Ok("stopped"));
        assert_eq!(gate.run("a", "render_photo", || 2).await.unwrap(), Ok(2));
    }

    /// Cancelling a photo does not stop an export, which has no point to
    /// stop at and would answer as if it had.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn cancel_leaves_an_export_alone() {
        let gate = Arc::new(gate(1));
        let g = gate.clone();
        let export = tokio::spawn(async move { g.run("a", "export", until_stopped).await });
        running(&gate, "a").await;
        assert!(!gate.stop("a"), "no photo is running");
        export.abort();
    }

    /// A job cancelled through `render_status` stops its render, and the
    /// account gets its turn back once the render has stopped.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn cancelling_a_job_stops_its_render() {
        let gate = Arc::new(gate(1));
        let jobs = crate::jobs::Jobs::default();
        let g = gate.clone();
        let out = jobs
            .run(
                "a",
                "render_photo",
                Duration::from_secs(60),
                Duration::from_millis(10),
                async move {
                    let ran = g.run("a", "render_photo", until_stopped).await?;
                    Ok(serde_json::json!(format!("{ran:?}")))
                },
            )
            .await;
        let text = out["content"][0]["text"].as_str().unwrap_or_default();
        let id = text
            .split("job ")
            .nth(1)
            .and_then(|s| s.split(':').next())
            .expect("the render outlasts the wait");
        running(&gate, "a").await;
        assert_eq!(
            jobs.status("a", Some(id), true)["isError"],
            false,
            "cancelled"
        );
        let again = tokio::time::timeout(Duration::from_secs(5), async {
            loop {
                if let Ok(ran) = gate.run("a", "render_photo", || 1).await.unwrap() {
                    return ran;
                }
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        })
        .await;
        assert_eq!(again.expect("the render must stop"), 1);
    }

    /// Work that would wait past the client's minute for another account's
    /// slot is refused instead of answering nobody.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn a_full_server_refuses_instead_of_queuing_past_the_minute() {
        let gate = Arc::new(Gate::new(1, Duration::from_millis(50)));
        let g = gate.clone();
        let first = tokio::spawn(async move { g.run("a", "render_photo", until_stopped).await });
        // a is busy before it holds the slot: wait for the slot itself.
        for _ in 0..500 {
            if gate.slots.available_permits() == 0 {
                break;
            }
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
        assert_eq!(gate.slots.available_permits(), 0, "a holds the slot");
        assert_eq!(
            gate.run("b", "render_photo", || 1).await.unwrap(),
            Err(NotRun::Full)
        );
        assert!(
            gate.busy.lock().unwrap().get("b").is_none(),
            "b's turn is given back"
        );
        assert!(gate.stop("a"));
        let _ = first.await;
    }

    /// The shared server renders drafts only, small and quick: a good photo
    /// at 1200 × 800 ran past the client's minute on one core.
    #[test]
    fn a_hosted_photo_is_a_small_quick_draft() {
        let mut args = serde_json::json!({"quality": "good", "w": 1200, "h": 800, "cam": 0});
        let note = super::bound_photo(&mut args).expect("it says what it lowered");
        assert_eq!(args["quality"], "draft");
        assert_eq!(
            (args["w"].as_u64(), args["h"].as_u64()),
            (Some(800), Some(533))
        );
        assert_eq!(args["max_s"], 45.0);
        assert_eq!(args["cam"], 0);
        assert!(note.contains("good to draft") && note.contains("1200×800 to 800×533"));

        let mut small = serde_json::json!({"w": 480, "h": 360, "max_s": 10.0});
        assert!(super::bound_photo(&mut small).is_none());
        assert_eq!(
            (small["quality"].as_str(), small["max_s"].as_f64()),
            (Some("draft"), Some(10.0))
        );

        let mut tall = serde_json::json!({"w": 600, "h": 1200});
        super::bound_photo(&mut tall);
        assert_eq!(
            (tall["w"].as_u64(), tall["h"].as_u64()),
            (Some(300), Some(600))
        );

        let mut cancel = serde_json::json!({"cancel": true});
        assert!(super::bound_photo(&mut cancel).is_none());
        assert_eq!(cancel, serde_json::json!({"cancel": true}));
    }

    #[test]
    fn a_name_is_never_a_path() {
        assert_eq!(
            super::clean_name("  ../../etc/passwd.newera "),
            "....etcpasswd"
        );
        assert_eq!(super::clean_name("Casa da praia.newera"), "Casa da praia");
    }
}
