//! What the editor in a browser tab opens on: the copy of the project the
//! tab kept for itself (`recovery_web`), or the project its address names
//! (`?project=…`, a cloud project or any file).
//!
//! The address used to win every time. An AI drove a tab for hours, the
//! account kept a copy hours old, and a refresh opened that copy — then the
//! tab's own copy, the only one with the work, was written over with it.
//! Now the tab's copy wins when it holds work its source has not got, and
//! when the address wins anyway, the tab's copy is set aside, not lost.
//! Pure, so it is tested off the browser.

/// The copy the tab kept, as far as choosing goes.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Local {
    /// The address of the project it was opened from (the `?project=` it
    /// came with), `None` for one that never came from anywhere, or that
    /// was kept by an editor too old to say.
    pub(crate) source: Option<String>,
    /// Whether its source is known to hold exactly this: just opened from
    /// it and not changed, or written to it and confirmed.
    pub(crate) confirmed: bool,
    /// When it was kept, ms since 1970 by the browser's clock.
    pub(crate) saved_at: f64,
    /// When its source last changed as this copy saw it, by the source's
    /// own clock: opened from it, or written to it. `None` from an editor
    /// too old to say.
    pub(crate) base: Option<f64>,
}

/// The project the address names, as fetched.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Incoming {
    /// The address.
    pub(crate) source: String,
    /// When its source last changed (ms since 1970), when it says: a cloud
    /// project does, a plain file does not.
    pub(crate) updated_at: Option<f64>,
}

/// What to open.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Start {
    /// Nothing kept, nothing asked: the editor's own start.
    Nothing,
    /// The tab's own copy.
    Local,
    /// The project the address names; `keep_local` when the tab's copy holds
    /// work nowhere else has, which is set aside before anything replaces it.
    Incoming { keep_local: bool },
}

/// Chooses between the tab's copy and the project the address asked for.
pub(crate) fn choose(local: Option<&Local>, incoming: Option<&Incoming>) -> Start {
    match (local, incoming) {
        (None, None) => Start::Nothing,
        (Some(_), None) => Start::Local,
        (None, Some(_)) => Start::Incoming { keep_local: false },
        (Some(local), Some(incoming)) => {
            // Its source already has it: whatever the address brings is that
            // or something newer.
            if local.confirmed {
                return Start::Incoming { keep_local: false };
            }
            let same = local.source.as_deref() == Some(incoming.source.as_str());
            // Work on this very project that its source has not got, and the
            // source has not changed since this copy last saw it — measured
            // by the source's own clock, so a change made elsewhere while
            // the tab was offline is not taken for an older one. A copy
            // that never said what it saw falls back on its own clock.
            let source_older = match (incoming.updated_at, local.base) {
                (None, _) => true,
                (Some(at), Some(base)) => at <= base,
                (Some(at), None) => at < local.saved_at,
            };
            if same && source_older {
                Start::Local
            } else {
                Start::Incoming { keep_local: true }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CLOUD: &str = "https://mcp.3dneweraai.com/account/projects/abc";

    fn local(source: Option<&str>, confirmed: bool, saved_at: f64) -> Local {
        Local {
            source: source.map(str::to_owned),
            confirmed,
            saved_at,
            base: None,
        }
    }

    fn incoming(source: &str, updated_at: Option<f64>) -> Incoming {
        Incoming {
            source: source.to_owned(),
            updated_at,
        }
    }

    /// The report: hours of an AI's work in the tab, the account's copy
    /// hours older, and a refresh on the same link. The tab's copy comes
    /// back, not the account's.
    #[test]
    fn a_refresh_never_trades_the_tabs_work_for_an_older_cloud_copy() {
        let hours_of_work = local(Some(CLOUD), false, 10_000_000.0);
        let stale_cloud = incoming(CLOUD, Some(1_000_000.0));
        assert_eq!(
            choose(Some(&hours_of_work), Some(&stale_cloud)),
            Start::Local
        );
        // A file that does not say when it changed is never newer than work
        // made on it here.
        let file = local(Some("../demo.newera"), false, 5.0);
        assert_eq!(
            choose(Some(&file), Some(&incoming("../demo.newera", None))),
            Start::Local
        );
    }

    /// The cloud copy changed after the tab's (an AI went on there with the
    /// tab closed): it opens, and the tab's copy is set aside, not dropped.
    /// The tab opened the cloud copy as it was at 1000 and worked offline
    /// until 4000; meanwhile the copy changed elsewhere at 3000. The tab's
    /// clock says its copy is newer, but the copy it started from is not the
    /// cloud's any more: the cloud's opens, and the tab's is set aside.
    #[test]
    fn a_cloud_copy_changed_since_the_tab_opened_it_is_not_overwritten() {
        let offline = Local {
            base: Some(1_000.0),
            ..local(Some(CLOUD), false, 4_000.0)
        };
        assert_eq!(
            choose(Some(&offline), Some(&incoming(CLOUD, Some(3_000.0)))),
            Start::Incoming { keep_local: true }
        );
        // Unchanged since the tab saw it: the tab's work wins.
        assert_eq!(
            choose(Some(&offline), Some(&incoming(CLOUD, Some(1_000.0)))),
            Start::Local
        );
    }

    #[test]
    fn a_newer_cloud_copy_opens_and_the_tabs_copy_is_kept_aside() {
        let tab = local(Some(CLOUD), false, 1_000.0);
        assert_eq!(
            choose(Some(&tab), Some(&incoming(CLOUD, Some(2_000.0)))),
            Start::Incoming { keep_local: true }
        );
    }

    /// Another project asked for: it opens, and unsaved work of the last one
    /// — or of one an older editor kept without saying where from — is kept
    /// aside.
    #[test]
    fn another_project_opens_without_losing_the_last_ones_work() {
        let other = incoming("https://mcp.3dneweraai.com/account/projects/xyz", None);
        assert_eq!(
            choose(Some(&local(Some(CLOUD), false, 1.0)), Some(&other)),
            Start::Incoming { keep_local: true }
        );
        assert_eq!(
            choose(Some(&local(None, false, 1.0)), Some(&other)),
            Start::Incoming { keep_local: true }
        );
    }

    /// A copy its source already holds is no work to lose: the address wins
    /// and nothing is set aside.
    #[test]
    fn a_copy_already_in_the_cloud_gives_way() {
        let synced = local(Some(CLOUD), true, 10_000_000.0);
        assert_eq!(
            choose(Some(&synced), Some(&incoming(CLOUD, Some(1.0)))),
            Start::Incoming { keep_local: false }
        );
    }

    /// Without an address the tab opens its own copy, and with neither, the
    /// editor's own start.
    #[test]
    fn without_an_address_the_tabs_copy_opens() {
        assert_eq!(choose(Some(&local(None, false, 1.0)), None), Start::Local);
        assert_eq!(choose(None, None), Start::Nothing);
        assert_eq!(
            choose(None, Some(&incoming(CLOUD, None))),
            Start::Incoming { keep_local: false }
        );
    }
}
