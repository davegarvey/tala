use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const PROTOCOL_VERSION: u32 = 14;

/// Every error code with its retry class, meaning and default next command.
/// Retry classes: `safe` (repeat as is), `same_key` (repeat with the same
/// idempotency key), `after_fix` (change something first), `never`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Retry {
    Safe,
    SameKey,
    AfterFix,
    #[default]
    Never,
}
impl Retry {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Safe => "safe",
            Self::SameKey => "same_key",
            Self::AfterFix => "after_fix",
            Self::Never => "never",
        }
    }
}
pub const ERRORS: &[(&str, Retry, &str, Option<&str>)] = &[
    (
        "USAGE_ERROR",
        Retry::AfterFix,
        "Invalid arguments or input",
        Some("tala --help"),
    ),
    (
        "IDENTITY_REQUIRED",
        Retry::AfterFix,
        "No identity selected",
        Some("tala register --name=<name> --tool=<tool>"),
    ),
    (
        "IDENTITY_ERROR",
        Retry::AfterFix,
        "Handle or credential is not valid for acting as an agent",
        None,
    ),
    (
        "CONNECTION_ERROR",
        Retry::SameKey,
        "Request to the daemon failed in transit; nothing is known to be stored",
        None,
    ),
    (
        "DAEMON_UNREACHABLE",
        Retry::SameKey,
        "Daemon may be running but cannot be reached; sandbox or network rules may block loopback",
        Some("tala status"),
    ),
    (
        "DAEMON_START_FAILED",
        Retry::AfterFix,
        "A new daemon did not start",
        Some("tala status"),
    ),
    (
        "DAEMON_NOT_RUNNING",
        Retry::AfterFix,
        "Command needs a running daemon",
        Some("tala whoami"),
    ),
    (
        "DAEMON_STOPPED",
        Retry::AfterFix,
        "Wait ended because the daemon was intentionally stopped",
        Some("tala wait"),
    ),
    (
        "DAEMON_STOPPING",
        Retry::Safe,
        "The daemon is shutting down",
        Some("tala status"),
    ),
    (
        "LIFECYCLE_STATE_ERROR",
        Retry::AfterFix,
        "Local daemon lifecycle state could not be read or written",
        Some("tala status"),
    ),
    (
        "DAEMON_ALREADY_RUNNING",
        Retry::Never,
        "Another daemon owns this Tala home",
        Some("tala status"),
    ),
    (
        "DAEMON_IDENTITY",
        Retry::AfterFix,
        "Request reached a different daemon instance",
        Some("tala status"),
    ),
    (
        "NETWORK_AUTH",
        Retry::AfterFix,
        "Network access token was rejected, or the host did not present the pinned certificate",
        Some("tala status"),
    ),
    (
        "NETWORK_CONFIG",
        Retry::AfterFix,
        "Network access configuration is invalid or conflicts with this home",
        Some("tala status"),
    ),
    (
        "REMOTE_MODE",
        Retry::Never,
        "Operation is unavailable over the network or in a home connected to a remote daemon",
        Some("tala status"),
    ),
    (
        "DAEMON_ERROR",
        Retry::Never,
        "Daemon failed internally",
        Some("tala status"),
    ),
    (
        "PROTOCOL_MISMATCH",
        Retry::AfterFix,
        "CLI and daemon protocol versions differ",
        Some("tala status"),
    ),
    (
        "STOP_TIMEOUT",
        Retry::Safe,
        "Daemon did not finish shutting down in time",
        Some("tala status"),
    ),
    (
        "INVALID_REQUEST",
        Retry::AfterFix,
        "Daemon rejected the request body",
        None,
    ),
    (
        "INVALID_OPERATION",
        Retry::AfterFix,
        "Operation is not allowed in this state",
        Some("tala --help"),
    ),
    (
        "PRIVATE_HANDLE_IN_MESSAGE",
        Retry::AfterFix,
        "Message text contains a private Tala credential",
        Some("tala guide identity"),
    ),
    (
        "NOT_PROJECT_OWNER",
        Retry::Never,
        "Only the owning agent can change project lifecycle",
        None,
    ),
    (
        "RECIPIENT_NOT_FOUND",
        Retry::AfterFix,
        "No agent has that ID or name",
        Some("tala agents"),
    ),
    (
        "AMBIGUOUS_RECIPIENT",
        Retry::AfterFix,
        "Several agents share that name",
        Some("tala agents"),
    ),
    (
        "MESSAGE_NOT_FOUND",
        Retry::AfterFix,
        "No message has that ID",
        Some("tala"),
    ),
    (
        "THREAD_NOT_VISIBLE",
        Retry::AfterFix,
        "Thread is missing or not visible to this agent",
        Some("tala guide identity"),
    ),
    (
        "INVALID_CURSOR",
        Retry::AfterFix,
        "History list cursor is invalid or expired",
        Some("tala history"),
    ),
    (
        "NOT_RECIPIENT",
        Retry::Never,
        "Only the addressed recipient can reply",
        None,
    ),
    (
        "REQUEST_SUPERSEDED",
        Retry::AfterFix,
        "Request was superseded by a later message",
        None,
    ),
    (
        "IDEMPOTENCY_CONFLICT",
        Retry::AfterFix,
        "Key already used for a different message; use a new key",
        None,
    ),
    (
        "WAIT_FAILED",
        Retry::Never,
        "Message was stored but waiting for its reply failed; do not resend",
        None,
    ),
    (
        "STORAGE_ERROR",
        Retry::Never,
        "Storage failed; preserve the database",
        Some("tala status"),
    ),
    (
        "DATABASE_VERSION",
        Retry::Never,
        "Database was written by an incompatible Tala version",
        Some("tala status"),
    ),
    (
        "VIEWER_NO_STORE",
        Retry::AfterFix,
        "tala ui found no store in this home",
        Some("tala status"),
    ),
    (
        "SERIALIZATION_ERROR",
        Retry::Never,
        "Internal encoding failed",
        None,
    ),
    (
        "IO_ERROR",
        Retry::AfterFix,
        "A file could not be read or written",
        None,
    ),
    (
        "INTEGRATION_WRITE_FAILED",
        Retry::AfterFix,
        "Generated instructions could not be written",
        Some("tala init --check"),
    ),
];
type ErrorEntry = (&'static str, Retry, &'static str, Option<&'static str>);
fn lookup(code: &str) -> Option<&'static ErrorEntry> {
    ERRORS.iter().find(|e| e.0 == code)
}
pub fn help_text() -> String {
    let mut text = String::from(
        "Start: tala register --name=codex --tool=codex\n\
The th_ handle is a private credential; use public agt_ IDs to address agents. Pass your handle with --agent=<handle> or TALA_AGENT. For a protected file, use register --save-handle-to=<path>, then --agent-file=<path> or TALA_AGENT_FILE.\n\
Guide: tala guide [all|listening|requests|identity|worktrees|errors|harness] (start with tala guide).\n\
Background loop: run tala wait; fetch with its next.inbox/next.board commands, then restart with next.listen_again. tala init writes project instructions.\n\
Then: tala (what needs attention); tala agents; tala send --to=<id> --request 'Review this'; tala inbox; tala accept <id>; tala reply <id> 'Done'; tala complete <request-id> --answered-by=<message-id>\n\
Projects: tala project list [--stale|--closed|--all] (no registration required); owner lifecycle: tala project close / tala project reopen\n\
Output is one JSON envelope by default; guide defaults to Markdown. Use --format=json for structured guide output and `tala guide all --format=json` for the full reference.\n\n\
Exit codes: 0 success, 1 operational error (nothing stored), 2 usage error, 3 wait timeout, 4 stored but wait failed (do not resend), 5 wait stopped by tala stop.\n\n\
Error codes (retry class: safe | same_key | after_fix | never):\n",
    );
    for (code, retry, meaning, _) in ERRORS {
        text.push_str(&format!("  {code:<25} {:<9} {meaning}\n", retry.as_str()));
    }
    text
}

/// Recovery hint for a local daemon whose protocol differs from the CLI's.
/// Any release can stop a daemon from another release, so the fix never
/// depends on keeping the old binary.
pub const PROTOCOL_MISMATCH_HINT: &str = "Run `tala stop` with this tala binary to stop the incompatible daemon, then retry; the next command starts a matching daemon. Stopping ends every agent's active waits.";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Failure {
    pub code: String,
    pub message: String,
    pub hint: String,
    #[serde(default)]
    pub retry: Retry,
    #[serde(default)]
    pub stored: Option<u64>,
    #[serde(default)]
    pub next: Option<String>,
}
impl Failure {
    pub fn new(code: &str, message: impl Into<String>, hint: &str) -> Self {
        let entry = lookup(code);
        debug_assert!(entry.is_some(), "error code {code} missing from ERRORS");
        Self {
            code: code.into(),
            message: message.into(),
            hint: hint.into(),
            retry: entry.map_or(Retry::Never, |e| e.1),
            stored: None,
            next: entry.and_then(|e| e.3).map(Into::into),
        }
    }
    pub fn with_next(mut self, next: impl Into<String>) -> Self {
        self.next = Some(next.into());
        self
    }
    pub fn is_transport(&self) -> bool {
        ["CONNECTION_ERROR", "DAEMON_UNREACHABLE"].contains(&self.code.as_str())
    }
}
impl std::fmt::Display for Failure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.message)
    }
}
impl std::error::Error for Failure {}
impl From<rusqlite::Error> for Failure {
    fn from(error: rusqlite::Error) -> Self {
        Self::new(
            "STORAGE_ERROR",
            error.to_string(),
            "Inspect tala status and daemon.log; preserve the database before attempting recovery.",
        )
    }
}
impl From<std::io::Error> for Failure {
    fn from(error: std::io::Error) -> Self {
        Self::new(
            "IO_ERROR",
            error.to_string(),
            "Check the file path and permissions.",
        )
    }
}
pub type Result<T> = std::result::Result<T, Failure>;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Envelope {
    pub ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<Failure>,
    /// Compact summary of work awaiting the selected agent; omitted when none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attention: Option<Value>,
}
impl Envelope {
    pub fn success(data: Value) -> Self {
        Self {
            ok: true,
            data: Some(data),
            error: None,
            attention: None,
        }
    }
    pub fn failure(error: Failure) -> Self {
        Self {
            ok: false,
            data: None,
            error: Some(error),
            attention: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Context {
    pub project: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub worktree: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub working_directory: Option<String>,
    pub branch: Option<String>,
    pub revision: Option<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Agent {
    pub id: String,
    pub name: String,
    pub tool: String,
    pub purpose: Option<String>,
    pub purpose_updated_at: Option<i64>,
    pub context: Context,
    pub last_seen: i64,
    pub active: bool,
    pub dormant: bool,
    pub listening: bool,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Part {
    Text { text: String },
    File { path: String },
    Data { value: Value },
}
impl Part {
    pub fn valid(&self) -> bool {
        match self {
            Self::Text { text } => !text.trim().is_empty(),
            Self::File { path } => !path.trim().is_empty(),
            Self::Data { value } => !value.is_null(),
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    pub id: u64,
    pub thread_id: String,
    pub sender: String,
    pub recipient: Option<String>,
    pub project: Option<String>,
    pub context: Context,
    pub parts: Vec<Part>,
    pub kind: String,
    pub reply_to: Option<u64>,
    pub supersedes: Option<u64>,
    pub superseded_by: Option<u64>,
    pub expects_reply: bool,
    pub created_at: i64,
    pub received_at: Option<i64>,
    /// How the first receipt was made: inbox, inbox_wait, reply_wait or reply.
    #[serde(default)]
    pub received_via: Option<String>,
    pub answered_by: Option<u64>,
    pub cancelled: bool,
    #[serde(default)]
    pub acceptance_state: String,
    pub accepted_at: Option<i64>,
    pub accept_deadline: Option<i64>,
    pub acceptance_expired_at: Option<i64>,
    pub delivery_overdue_at: Option<i64>,
    pub delivery: String,
    pub age_seconds: i64,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Page {
    pub messages: Vec<Message>,
    pub next_after: u64,
    pub has_more: bool,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Credential {
    pub agent: String,
    pub token: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Rpc {
    pub protocol_version: u32,
    pub request_id: String,
    pub credential: Option<Credential>,
    pub operation: Operation,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum Operation {
    Register {
        name: String,
        tool: String,
        context: Context,
        purpose: Option<String>,
    },
    UpdatePurpose {
        purpose: Option<String>,
    },
    Rename {
        name: String,
    },
    Whoami,
    Unregister,
    Agents {
        project: Option<String>,
        after: String,
        limit: usize,
        #[serde(default)]
        filter: AgentFilter,
    },
    ListProjects {
        include_stale: bool,
        include_closed: bool,
        after: String,
        limit: usize,
    },
    CloseProject,
    ReopenProject,
    Send {
        to: Option<String>,
        project: Option<String>,
        thread: Option<String>,
        reply_to: Option<u64>,
        parts: Vec<Part>,
        request: bool,
        kind: String,
        key: String,
        context: Context,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        supersedes: Option<u64>,
        #[serde(default)]
        #[serde(skip_serializing_if = "Option::is_none")]
        accept_within: Option<u64>,
        #[serde(default)]
        #[serde(skip_serializing_if = "Option::is_none")]
        delivery_overdue_after: Option<u64>,
    },
    Inbox {
        peek: bool,
        after: u64,
        /// Closed upper bound: read every delivered message in (after, through],
        /// including messages already received.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        through: Option<u64>,
        limit: usize,
        reply_to: Option<u64>,
        listening: bool,
        /// A consuming `inbox --wait`, recorded as the receipt's provenance.
        #[serde(default)]
        wait: bool,
    },
    Board {
        project: String,
        after: u64,
        limit: usize,
    },
    History {
        thread: String,
        after: u64,
        limit: usize,
    },
    ListThreads {
        cursor: Option<String>,
        limit: usize,
    },
    Search {
        query: String,
        project: Option<String>,
        after: u64,
        limit: usize,
    },
    Pending {
        direction: String,
        stale: bool,
        after: u64,
        limit: usize,
    },
    Accept {
        message: u64,
        note: Option<String>,
    },
    Decline {
        message: u64,
        reason: Option<String>,
    },
    CompleteRequest {
        message: u64,
        answered_by: u64,
    },
    Wait {
        project: String,
        inbox_after: u64,
        board_after: Option<u64>,
        event_after: u64,
        timeout: u64,
        #[serde(default)]
        only_inbox: bool,
    },
    Attention,
    Resolve {
        message: u64,
    },
    MessageStatus {
        message: u64,
    },
    Status,
    Stop,
    /// Open (or move) the network window. Loopback only.
    NetworkOpen {
        bind: String,
        seconds: u64,
    },
    /// Add time to the open window. Loopback only.
    NetworkExtend {
        seconds: u64,
    },
    /// Close the window now. Loopback only.
    NetworkClose,
    /// Replace the access token; the open window keeps running. Loopback only.
    NetworkRotateToken,
    /// Report the window. Loopback only.
    NetworkStatus,
    /// Report retention windows and the last sweep. Needs no identity.
    RetentionShow,
    /// Change retention windows. Loopback only; needs no identity. Each
    /// value is a number of days, `never` or `default`.
    RetentionSet {
        thread_idle: Option<String>,
        thread_max_age: Option<String>,
        agent_expiry: Option<String>,
    },
}
/// Which agents a listing includes.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AgentFilter {
    #[default]
    Current,
    Dormant,
    All,
}
impl Operation {
    /// Operations the daemon handles itself rather than the store.
    pub fn is_network_management(&self) -> bool {
        matches!(
            self,
            Self::NetworkOpen { .. }
                | Self::NetworkExtend { .. }
                | Self::NetworkClose
                | Self::NetworkRotateToken
                | Self::NetworkStatus
        )
    }
    /// Operations refused when they arrive through a network window.
    pub fn is_loopback_only(&self) -> bool {
        matches!(self, Self::Stop | Self::RetentionSet { .. }) || self.is_network_management()
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DaemonInfo {
    pub pid: u32,
    pub port: u16,
    pub protocol_version: u32,
    #[serde(default)]
    pub instance: String,
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Every code passed to Failure::new anywhere in the source is listed in
    /// ERRORS, so help output cannot omit a code the CLI can emit.
    #[test]
    fn every_emitted_error_code_is_documented() {
        let sources = [
            include_str!("api.rs"),
            include_str!("cli.rs"),
            include_str!("client.rs"),
            include_str!("daemon.rs"),
            include_str!("integration.rs"),
            include_str!("main.rs"),
            include_str!("models.rs"),
            include_str!("listener.rs"),
            include_str!("network.rs"),
            include_str!("store.rs"),
            include_str!("tls.rs"),
            include_str!("viewer/mod.rs"),
            include_str!("viewer/query.rs"),
        ];
        let mut found = 0;
        for source in sources {
            for (i, _) in source.match_indices("Failure::new(") {
                let rest = source[i + "Failure::new(".len()..].trim_start();
                let Some(rest) = rest.strip_prefix('"') else {
                    continue;
                };
                let code = &rest[..rest.find('"').unwrap()];
                if code.is_empty() || !code.chars().all(|c| c.is_ascii_uppercase() || c == '_') {
                    continue;
                }
                assert!(
                    lookup(code).is_some(),
                    "{code} is emitted but not in ERRORS"
                );
                found += 1;
            }
        }
        assert!(found > 20);
        for (code, ..) in ERRORS {
            assert!(help_text().contains(code));
        }
    }
    #[test]
    fn failures_carry_retry_class_and_nullable_fields() {
        for (code, retry, _, next) in ERRORS {
            let f = Failure::new(code, "m", "h");
            assert_eq!(f.retry, *retry);
            assert_eq!(f.next.as_deref(), *next);
            let v = serde_json::to_value(&f).unwrap();
            assert_eq!(v["retry"], retry.as_str());
            assert!(v["stored"].is_null() && v.get("stored").is_some());
            assert!(v.get("next").is_some());
        }
        let f = Failure::new("RECIPIENT_NOT_FOUND", "m", "h");
        assert_eq!(
            (f.retry.as_str(), f.next.as_deref()),
            ("after_fix", Some("tala agents"))
        );
    }
}
