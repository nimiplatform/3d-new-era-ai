//! Heavy work as jobs: a render or an export runs on its own, apart from the
//! request that asked for it.
//!
//! An MCP client gives up on a call after about a minute. The request starts
//! a job and waits for it a while; a job that takes longer answers with its
//! id, and `render_status` gives its result once it ends. The work goes on
//! whether or not anyone waits, and its result is kept for an hour.
//!
//! The account's turn is not the job's to keep: it belongs to the work itself
//! (the engine's gate), and comes back only when the work has really ended.
//! Cancelling a job, or a job running out of time, drops its work, which
//! tells the work to stop at its next safe point; until it has, the account
//! still has a render running, and is told so.

use std::collections::HashMap;
use std::future::Future;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

/// How long a call waits for its job before answering with the job's id:
/// under the minute after which MCP clients give up.
pub const WAIT: Duration = Duration::from_secs(45);

/// How long a finished job's result is kept for `render_status`.
pub const KEPT: Duration = Duration::from_secs(3600);

/// How a job stands.
#[derive(Debug, Clone)]
enum State {
    Running,
    Done(Value),
    Failed(String),
}

/// One job: whose, what, since when, how it stands, and the handle that
/// stops its work.
#[derive(Debug)]
struct Job {
    account: String,
    tool: String,
    started: Instant,
    ended: Mutex<Option<Instant>>,
    state: Mutex<State>,
    work: Mutex<Option<tokio::task::AbortHandle>>,
    done: tokio::sync::watch::Sender<bool>,
}

impl Job {
    /// Ends the job, if it is still running: keeps how it ended and wakes
    /// whoever waits. A job already ended (cancelled, or out of time) keeps
    /// that.
    fn end(&self, state: State) {
        if let Ok(mut now) = self.state.lock()
            && matches!(*now, State::Running)
        {
            *now = state;
        }
        if let Ok(mut ended) = self.ended.lock() {
            ended.get_or_insert_with(Instant::now);
        }
        self.done.send_replace(true);
    }

    /// Drops the job's work, which then stops at its next safe point.
    fn stop(&self) {
        if let Some(work) = self.work.lock().ok().and_then(|mut w| w.take()) {
            work.abort();
        }
    }

    fn state(&self) -> State {
        self.state
            .lock()
            .map_or(State::Failed("the job's state was lost".into()), |s| {
                s.clone()
            })
    }

    fn running(&self) -> bool {
        matches!(self.state(), State::Running)
    }
}

/// A tool's answer, as the protocol has it (`CallToolResult` as JSON).
fn said(text: impl Into<String>) -> Value {
    json!({"content": [{"type": "text", "text": text.into()}], "isError": false})
}

fn refused(text: impl Into<String>) -> Value {
    json!({"content": [{"type": "text", "text": text.into()}], "isError": true})
}

/// The jobs running and recently ended.
#[derive(Debug, Default)]
pub struct Jobs {
    jobs: Mutex<HashMap<String, Arc<Job>>>,
}

impl Jobs {
    /// The account's running job, if any.
    #[must_use]
    pub fn running_for(&self, account: &str) -> Option<String> {
        let jobs = self.jobs.lock().ok()?;
        jobs.iter()
            .find(|(_, j)| j.account == account && j.running())
            .map(|(id, _)| id.clone())
    }

    /// Runs `work` as a job for `account`, stopped after `limit`, and waits
    /// for it up to `wait`. Answers the tool's result when it ends in time,
    /// and otherwise the job's id to ask `render_status` with. The job goes
    /// on whether or not the caller is still there.
    pub async fn run<W>(
        &self,
        account: &str,
        tool: &str,
        limit: Duration,
        wait: Duration,
        work: W,
    ) -> Value
    where
        W: Future<Output = anyhow::Result<Value>> + Send + 'static,
    {
        let id = crate::secret::id();
        let (done, mut ended) = tokio::sync::watch::channel(false);
        let job = Arc::new(Job {
            account: account.to_owned(),
            tool: tool.to_owned(),
            started: Instant::now(),
            ended: Mutex::new(None),
            state: Mutex::new(State::Running),
            work: Mutex::new(None),
            done,
        });
        if let Ok(mut jobs) = self.jobs.lock() {
            jobs.insert(id.clone(), job.clone());
        }
        let named = tool.to_owned();
        let limited = tokio::spawn(async move {
            match tokio::time::timeout(limit, work).await {
                Ok(Ok(result)) => State::Done(result),
                Ok(Err(err)) => State::Failed(format!("{named} failed: {err:#}")),
                Err(_) => State::Failed(format!(
                    "{named} took longer than {} s and was stopped",
                    limit.as_secs()
                )),
            }
        });
        if let Ok(mut handle) = job.work.lock() {
            *handle = Some(limited.abort_handle());
        }
        let running = job.clone();
        tokio::spawn(async move {
            // An aborted job was ended by whoever aborted it.
            if let Ok(state) = limited.await {
                running.end(state);
            }
        });
        if tokio::time::timeout(wait, ended.wait_for(|d| *d))
            .await
            .is_ok()
        {
            return self.collect(&id);
        }
        said(format!(
            "{tool} is still running as job {id}: ask render_status with job={id} in a little \
             while for its result. It goes on whether or not you wait."
        ))
    }

    /// Takes an ended job's result out.
    fn collect(&self, id: &str) -> Value {
        let job = self.jobs.lock().ok().and_then(|mut jobs| jobs.remove(id));
        match job.map(|j| j.state()) {
            Some(State::Done(result)) => result,
            Some(State::Failed(why)) => refused(why),
            Some(State::Running) | None => refused(format!("no job {id}")),
        }
    }

    /// `render_status`: how the account's job `id` stands, its result once it
    /// ended, or, with `cancel`, the job stopped.
    #[must_use]
    pub fn status(&self, account: &str, id: Option<&str>, cancel: bool) -> Value {
        let Some(id) = id.filter(|i| !i.is_empty()) else {
            return match self.running_for(account) {
                Some(job) => said(format!("job {job} is running")),
                None => said("no job is running for this account"),
            };
        };
        let job = self
            .jobs
            .lock()
            .ok()
            .and_then(|jobs| jobs.get(id).cloned())
            .filter(|j| j.account == account);
        let Some(job) = job else {
            return refused(format!(
                "no job {id} for this account (a result is kept an hour after it ends)"
            ));
        };
        if cancel && job.running() {
            job.end(State::Failed(format!("{} was cancelled", job.tool)));
            job.stop();
            return said(format!(
                "job {id} cancelled: its work stops at its next safe point, and the account can \
                 render again once it has"
            ));
        }
        if job.running() {
            return said(format!(
                "job {id} ({}) is running, {} s so far",
                job.tool,
                job.started.elapsed().as_secs()
            ));
        }
        self.collect(id)
    }

    /// Forgets jobs that ended more than [`KEPT`] ago.
    pub fn sweep(&self) {
        if let Ok(mut jobs) = self.jobs.lock() {
            jobs.retain(|_, j| {
                j.ended
                    .lock()
                    .ok()
                    .and_then(|e| *e)
                    .is_none_or(|e| e.elapsed() < KEPT)
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicBool, Ordering};

    use super::*;

    async fn work(sleep_ms: u64) -> anyhow::Result<Value> {
        tokio::time::sleep(Duration::from_millis(sleep_ms)).await;
        Ok(said("rendered"))
    }

    /// Work that says when it is dropped: what stops a render at its next
    /// safe point.
    struct Dropped(Arc<AtomicBool>);

    impl Drop for Dropped {
        fn drop(&mut self) {
            self.0.store(true, Ordering::SeqCst);
        }
    }

    fn endless(dropped: Arc<AtomicBool>) -> impl Future<Output = anyhow::Result<Value>> {
        let guard = Dropped(dropped);
        async move {
            let _guard = guard;
            tokio::time::sleep(Duration::from_secs(60)).await;
            Ok(said("never"))
        }
    }

    fn text(v: &Value) -> String {
        v["content"][0]["text"]
            .as_str()
            .unwrap_or_default()
            .to_owned()
    }

    fn job_id(answer: &Value) -> String {
        text(answer)
            .split("job ")
            .nth(1)
            .and_then(|s| s.split(':').next())
            .unwrap()
            .to_owned()
    }

    async fn wait_until(flag: &AtomicBool) {
        for _ in 0..500 {
            if flag.load(Ordering::SeqCst) {
                return;
            }
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
        panic!("never happened");
    }

    /// A job that ends while the call waits answers its result.
    #[tokio::test]
    async fn a_quick_job_answers_its_result() {
        let jobs = Jobs::default();
        let out = jobs
            .run(
                "a",
                "render_photo",
                Duration::from_secs(5),
                Duration::from_secs(5),
                work(10),
            )
            .await;
        assert_eq!(text(&out), "rendered");
        assert!(jobs.running_for("a").is_none());
    }

    /// A client that gives up waiting does not stop the work: its result
    /// waits for `render_status`.
    #[tokio::test]
    async fn a_client_that_gives_up_leaves_the_job_running() {
        let jobs = Arc::new(Jobs::default());
        let gave_up = tokio::time::timeout(
            Duration::from_millis(20),
            jobs.run(
                "a",
                "render_photo",
                Duration::from_secs(5),
                Duration::from_secs(5),
                work(150),
            ),
        )
        .await;
        assert!(gave_up.is_err(), "the client stopped waiting");
        let id = jobs.running_for("a").expect("the render goes on");
        tokio::time::sleep(Duration::from_millis(300)).await;
        assert_eq!(text(&jobs.status("a", Some(&id), false)), "rendered");
    }

    /// A job past its time limit has its work dropped, and says so.
    #[tokio::test]
    async fn a_job_out_of_time_is_stopped() {
        let jobs = Jobs::default();
        let dropped = Arc::new(AtomicBool::new(false));
        let out = jobs
            .run(
                "a",
                "render_photo",
                Duration::from_millis(50),
                Duration::from_secs(5),
                endless(dropped.clone()),
            )
            .await;
        assert!(text(&out).contains("took longer than"), "{out}");
        assert_eq!(out["isError"], true);
        assert!(dropped.load(Ordering::SeqCst), "the work was told to stop");
        assert!(jobs.running_for("a").is_none());
    }

    /// A job longer than the wait answers its id; `render_status` says it is
    /// running, then gives the result once, and only to its account.
    #[tokio::test]
    async fn a_long_job_is_followed_by_its_id() {
        let jobs = Jobs::default();
        let out = jobs
            .run(
                "a",
                "render_photo",
                Duration::from_secs(5),
                Duration::from_millis(10),
                work(100),
            )
            .await;
        let id = job_id(&out);
        assert!(text(&jobs.status("a", Some(&id), false)).contains("running"));
        assert!(
            jobs.status("b", Some(&id), false)["isError"] == true,
            "another account's job is not there"
        );
        tokio::time::sleep(Duration::from_millis(200)).await;
        assert_eq!(text(&jobs.status("a", Some(&id), false)), "rendered");
        assert_eq!(
            jobs.status("a", Some(&id), false)["isError"],
            true,
            "given once"
        );
    }

    /// Cancelling a job drops its work, which is what stops a render; the
    /// job's result says it was cancelled, not what the work would have said.
    #[tokio::test]
    async fn cancel_drops_the_work() {
        let jobs = Jobs::default();
        let dropped = Arc::new(AtomicBool::new(false));
        let out = jobs
            .run(
                "a",
                "render_photo",
                Duration::from_secs(60),
                Duration::from_millis(10),
                endless(dropped.clone()),
            )
            .await;
        let id = job_id(&out);
        assert!(!dropped.load(Ordering::SeqCst));
        assert!(text(&jobs.status("b", Some(&id), true)).contains("no job"));
        assert!(text(&jobs.status("a", Some(&id), true)).contains("cancelled"));
        wait_until(&dropped).await;
        assert!(jobs.running_for("a").is_none());
        let after = jobs.status("a", Some(&id), false);
        assert!(text(&after).contains("was cancelled"), "{after}");
    }
}
