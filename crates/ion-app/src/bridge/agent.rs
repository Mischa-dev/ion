//! `Agent` QML singleton: runs Ion Agent tasks (`ion_agent::Task`).
//!
//! The address bar starts a task with `start`. Model calls run on a worker
//! thread; browser tools run in QML, because they read web views:
//!
//! 1. `toolRequested(task, call, tool, tab)`: QML looks up the tab's address
//!    and calls `authorize(task, call, url)`, which checks the call and asks
//!    the safety model.
//! 2. "allow": QML reads the call with `callJson`, runs it and reports with
//!    `toolResult`. "ask": the task's JSON carries a prompt; the person's
//!    answer goes to `answer`, and `toolApproved(task, call)` follows if they
//!    allowed it. "deny": the task carries on without it. "paused": the
//!    person has the tab (`takeOver`); `toolRequested` comes again after
//!    `handBack`.
//!
//! Every change emits `taskChanged(task)`; `taskJson` describes a task.
//! Finished conversations are kept for `ai.keepConversationsDays`
//! (`ion_agent::history`): `conversationsJson` lists them and `reopen`
//! carries one on. Nothing runs until `[ai] enable = true`.

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qml_singleton]
        #[qproperty(i32, revision, READ, NOTIFY)]
        #[namespace = "ion"]
        type Agent = super::AgentRust;

        /// Address-bar rows for `input` when it is addressed to an agent
        /// (`@ion …`, `!ai …`), as `PaletteSearch` rows in JSON; `"[]"`
        /// otherwise or while agents are off.
        #[qinvokable]
        fn suggest(self: &Agent, input: &QString) -> QString;

        /// Start the task `input` asks for (`@ion …` or `!ai …`) on the tab
        /// `tab`, now showing `url` titled `title` with `selection` selected.
        /// Returns the task id, or -1 when `input` isn't for an agent or
        /// agents are off.
        #[qinvokable]
        fn start(
            self: Pin<&mut Agent>,
            input: &QString,
            tab: i32,
            url: &QString,
            title: &QString,
            selection: &QString,
        ) -> i32;

        /// Ask `question` as a follow-up to `task` once it has answered (or
        /// failed or stopped), from its tab now showing `url` titled
        /// `title`. False while it is still working.
        #[qinvokable]
        #[cxx_name = "followUp"]
        fn follow_up(
            self: Pin<&mut Agent>,
            task: i32,
            question: &QString,
            url: &QString,
            title: &QString,
        ) -> bool;

        /// The task as JSON: `{id, agent, agentName, tab, question, status,
        /// steps: [{text, status}], answer, draft, error, prompt, acting,
        /// takenOver, opened, earlier}`, where `prompt` is `{text, detail, choices: [{id,
        /// label}]}` while waiting for the person, `draft` is the answer
        /// as far as the model has written it, `acting` says the agent
        /// has been changing the page, `takenOver` that the person took one
        /// of its tabs back, and `opened` lists the background tabs it
        /// opened as `[{tab, title}]`, and `earlier` holds the questions
        /// before this one as `[{question, steps, answer, error, status}]`.
        /// Empty for unknown ids.
        #[qinvokable]
        #[cxx_name = "taskJson"]
        fn task_json(self: &Agent, task: i32) -> QString;

        /// The newest task started on `tab` or working in it, or -1.
        #[qinvokable]
        #[cxx_name = "latestTask"]
        fn latest_task(self: &Agent, tab: i32) -> i32;

        /// Ask the safety model about the tool call `call` of `task`, whose
        /// tab now shows `url`: "allow", "ask", "deny", or "paused" while the
        /// person has taken the tab back (`toolRequested` comes again once
        /// they hand it back).
        #[qinvokable]
        fn authorize(self: Pin<&mut Agent>, task: i32, call: &QString, url: &QString) -> QString;

        /// Like `authorize`, for a read_tabs call: `tabs` is JSON, `[{tab,
        /// url}]` for every open tab, and each tab it names is checked on
        /// its own, with one question for all the ones that ask.
        #[qinvokable]
        #[cxx_name = "authorizeTabs"]
        fn authorize_tabs(
            self: Pin<&mut Agent>,
            task: i32,
            call: &QString,
            tabs: &QString,
        ) -> QString;

        /// What an allowed call does, for the code that runs it: `{tool,
        /// element, text, url, after, allowSubmit, tabs}`, where `after` is
        /// the tab a new background tab goes after and `tabs` the ones
        /// read_tabs may read.
        #[qinvokable]
        #[cxx_name = "callJson"]
        fn call_json(self: &Agent, task: i32, call: &QString) -> QString;

        /// The person takes `tab` (the task's own or one it opened) back:
        /// the agent waits before its next step there until `handBack`.
        #[qinvokable]
        #[cxx_name = "takeOver"]
        fn take_over(self: Pin<&mut Agent>, task: i32, tab: i32);

        /// Hand every tab the person took from `task` back to it.
        #[qinvokable]
        #[cxx_name = "handBack"]
        fn hand_back(self: Pin<&mut Agent>, task: i32);

        /// Whether an agent is at work in `tab` (changing the page it was
        /// asked from, or in a background tab it opened), for the ring on
        /// the tab's icon.
        #[qinvokable]
        #[cxx_name = "actingOn"]
        fn acting_on(self: &Agent, tab: i32) -> bool;

        /// The person answered the task's prompt with a choice id.
        #[qinvokable]
        fn answer(self: Pin<&mut Agent>, task: i32, choice: &QString);

        /// A tool finished. `payload` is JSON: `{url, title, text,
        /// elements}` for read_page, `{tabs: [{tabId, title, url,
        /// current}]}` for list_tabs, `{pages: [{tab, url, title, text}],
        /// failed: [{tab, error}]}` for read_tabs, `{url, title}` for go_to, `{tabId, url, title}` for
        /// open_tab, `{}` for click and fill, or
        /// `{error}` when `ok` is false.
        #[qinvokable]
        #[cxx_name = "toolResult"]
        fn tool_result(
            self: Pin<&mut Agent>,
            task: i32,
            call: &QString,
            ok: bool,
            payload: &QString,
        );

        #[qinvokable]
        fn stop(self: Pin<&mut Agent>, task: i32);

        /// Stop every running task (the global stop).
        #[qinvokable]
        #[cxx_name = "stopAll"]
        fn stop_all(self: Pin<&mut Agent>);

        /// Forget a finished task. Its conversation stays saved.
        #[qinvokable]
        fn dismiss(self: Pin<&mut Agent>, task: i32);

        /// Saved conversations, newest first, as JSON: `[{key, agent, agentName,
        /// question, last, site, updated, count, open}]`, where `question`
        /// is the first one, `last` the newest, `updated` Unix seconds and
        /// `open` says a task is showing it now.
        #[qinvokable]
        #[cxx_name = "conversationsJson"]
        fn conversations_json(self: &Agent) -> QString;

        /// Carry on the saved conversation `key` from `tab`: the task id
        /// showing it (an open one if there is one), or -1.
        #[qinvokable]
        fn reopen(self: Pin<&mut Agent>, key: &QString, tab: i32) -> i32;

        /// Forget the saved conversation `key`.
        #[qinvokable]
        #[cxx_name = "forgetConversation"]
        fn forget_conversation(self: Pin<&mut Agent>, key: &QString);

        /// Forget every saved conversation.
        #[qinvokable]
        #[cxx_name = "forgetConversations"]
        fn forget_conversations(self: Pin<&mut Agent>);

        /// An answer's Markdown as the small HTML subset `Text` renders:
        /// paragraphs, lists, `code` and **bold**.
        #[qinvokable]
        #[cxx_name = "answerHtml"]
        fn answer_html(self: &Agent, markdown: &QString) -> QString;

        /// The model services the setup offers, and the current setup, as
        /// JSON: `{enabled, preset, provider, baseUrl, model, keyEnv,
        /// presets: [{id, name, blurb, provider, baseUrl, model, keyEnv,
        /// needsKey, keyPage, local}]}`.
        #[qinvokable]
        #[cxx_name = "setupJson"]
        fn setup_json(self: &Agent) -> QString;

        /// Check a setup before saving it by listing the service's models,
        /// with `key`, or the saved or environment key when `key` is empty.
        /// Answered by `setupTested`.
        #[qinvokable]
        #[cxx_name = "testSetup"]
        fn test_setup(
            self: Pin<&mut Agent>,
            preset: &QString,
            base_url: &QString,
            model: &QString,
            key: &QString,
        );

        /// Save a setup and turn Ion Agent on: `key`, when given, goes in
        /// the system keyring, the rest in Ion's settings. Answered by
        /// `setupSaved`.
        #[qinvokable]
        #[cxx_name = "saveSetup"]
        fn save_setup(
            self: Pin<&mut Agent>,
            preset: &QString,
            base_url: &QString,
            model: &QString,
            key: &QString,
        );

        /// Find where the current setup's key comes from. Answered by
        /// `keyChecked`.
        #[qinvokable]
        #[cxx_name = "checkKey"]
        fn check_key(self: Pin<&mut Agent>);

        /// Forget the key saved for the current setup's service. Answered
        /// by `keyChecked`.
        #[qinvokable]
        #[cxx_name = "forgetKey"]
        fn forget_key(self: Pin<&mut Agent>);

        /// Someone asked Ion Agent while it isn't on: `input` is what they
        /// asked, to ask once it is set up.
        #[qsignal]
        #[cxx_name = "setupRequested"]
        fn setup_requested(self: Pin<&mut Agent>, input: &QString);

        /// `models` is a JSON list of model ids when `ok`.
        #[qsignal]
        #[cxx_name = "setupTested"]
        fn setup_tested(self: Pin<&mut Agent>, ok: bool, message: &QString, models: &QString);

        /// `error` is empty once saved.
        #[qsignal]
        #[cxx_name = "setupSaved"]
        fn setup_saved(self: Pin<&mut Agent>, error: &QString);

        /// `source` is "keyring", "environment", "notNeeded" or "missing";
        /// `store` says where saved keys go ("system keyring", "Keychain",
        /// "a private file"); `error` says why forgetting failed.
        #[qsignal]
        #[cxx_name = "keyChecked"]
        fn key_checked(self: Pin<&mut Agent>, source: &QString, store: &QString, error: &QString);

        #[qsignal]
        #[cxx_name = "taskChanged"]
        fn task_changed(self: Pin<&mut Agent>, task: i32);

        #[qsignal]
        #[cxx_name = "toolRequested"]
        fn tool_requested(
            self: Pin<&mut Agent>,
            task: i32,
            call: &QString,
            tool: &QString,
            tab: i32,
        );

        #[qsignal]
        #[cxx_name = "toolApproved"]
        fn tool_approved(self: Pin<&mut Agent>, task: i32, call: &QString);
    }

    impl cxx_qt::Threading for Agent {}
}

use std::collections::{BTreeMap, BTreeSet};
use std::pin::Pin;
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};
use std::time::{Duration, Instant, SystemTime};

use cxx_qt::{CxxQtType, Threading};
use cxx_qt_lib::QString;
use ion_agent::history::{Conversation, History};
use ion_agent::model::Model;
use ion_agent::provider::{self, Kind};
use ion_agent::task::Context;
use ion_agent::tool::{
    Clicks, Element, Plan, PlanError, TabInfo, TabPage, Use, batch_prompt, page_result, plan,
    tab_argument, tab_pages_result, tabs_result,
};
use ion_agent::{Next, Reply, Status, Task, Tool, ToolCall, ToolOutcome, invoke, keys};
use ion_safety::{Choice, Prompt, Verdict};
use serde_json::{Value, json};

/// How careful clicks are, from `[safety]` in config.
fn clicks(payment_fields: bool) -> Clicks {
    let safety = ion_config::global().config().safety.clone();
    Clicks {
        ask_unclear: safety.unclear_buttons == ion_config::UnclearButtons::Ask,
        payments_are_purchases: safety.payment_pages != ion_config::PaymentPages::Off,
        payment_fields,
    }
}

/// A tool call waiting for the person's answer: one prompt, or one per
/// site for read_tabs, asked as one question.
struct Pending {
    call: String,
    /// The prompts, with the tabs they are about.
    prompts: Vec<(u64, Prompt)>,
}

/// What a read_tabs call may read, as its tabs are checked.
#[derive(Default)]
struct Reading {
    allowed: Vec<u64>,
    /// Tabs it may not read, and why: "you said no".
    skipped: Vec<(u64, String)>,
}

struct Running {
    task: Task,
    /// The call being run and its tool, between `toolRequested` and
    /// `toolResult`.
    call: Option<(ToolCall, Tool)>,
    /// The tab that call works on: the task's own or one it opened.
    target: u64,
    /// The checked call, once `authorize` has read it.
    plan: Option<Plan>,
    pending: Option<Pending>,
    reading: Option<Reading>,
    /// The call waiting for the person to hand the tab back.
    paused: Option<String>,
    /// What the last read of each tab's page numbered.
    elements: BTreeMap<u64, Vec<Element>>,
    /// Tabs whose last read found a card field or payment form.
    payment_pages: BTreeSet<u64>,
    /// Background tabs the task opened, oldest first, with their titles.
    opened: Vec<(u64, String)>,
    /// The agent has been changing the page.
    acted: bool,
    /// Its saved conversation's key, and how many exchanges are saved.
    key: String,
    saved: usize,
    started: u64,
    /// The page the first question was asked from.
    asked_from: (String, String),
    /// It failed because Ion Agent isn't set up (no key or model).
    needs_setup: bool,
}

impl Running {
    fn new(task: Task, key: String, started: u64, asked_from: (String, String)) -> Running {
        let saved = task.saved_exchanges().len();
        Running {
            target: task.tab,
            task,
            call: None,
            plan: None,
            pending: None,
            reading: None,
            paused: None,
            elements: BTreeMap::new(),
            payment_pages: BTreeSet::new(),
            opened: Vec::new(),
            acted: false,
            key,
            saved,
            started,
            asked_from,
            needs_setup: false,
        }
    }

    /// The tab the task was asked from, then the tabs it opened.
    fn tabs(&self) -> impl Iterator<Item = u64> + '_ {
        std::iter::once(self.task.tab).chain(self.opened.iter().map(|t| t.0))
    }
}

#[derive(Default)]
pub struct AgentRust {
    revision: i32,
    tasks: BTreeMap<i32, Running>,
    next_id: i32,
}

fn enabled() -> bool {
    ion_config::global().config().ai.enable
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// Saved conversations, opened on first use and kept in step with config.
fn history() -> MutexGuard<'static, History> {
    static HISTORY: OnceLock<Mutex<History>> = OnceLock::new();
    let days = ion_config::global().config().ai.keep_conversations_days;
    let mut history = HISTORY
        .get_or_init(|| {
            let history = match ion_session::paths::data_dir() {
                Some(dir) => History::open(dir.join("agent/conversations.json"), days, now()),
                None => History::in_memory(days),
            };
            Mutex::new(history)
        })
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    history.set_keep_days(days, now());
    history
}

/// The site part of `url` for lists: "github.com".
fn site_of(url: &str) -> String {
    host_of(url)
        .map(|h| h.strip_prefix("www.").unwrap_or(&h).to_owned())
        .unwrap_or_default()
}

/// Agents that can be asked from the address bar, as (id, name): Ion
/// Agent, then each `[agents.<id>]` with a model of its own.
fn askable() -> Vec<(String, String)> {
    let config = ion_config::global().config();
    let safety = ion_safety::global();
    let mut agents = vec![(
        invoke::DEFAULT_AGENT.to_owned(),
        safety.policy().display_name(invoke::DEFAULT_AGENT),
    )];
    for (id, profile) in &config.agents.profiles {
        if !profile.model.trim().is_empty()
            && id != invoke::DEFAULT_AGENT
            && ion_safety::policy::is_valid_id(id)
        {
            agents.push((id.clone(), safety.policy().display_name(id)));
        }
    }
    agents
}

/// How to reach the model `agent` runs on: its own `[agents.<id>]` model,
/// or `[ai]` for Ion Agent. The key is looked up when connecting, off the
/// UI thread, because the keyring may take a moment (or ask to unlock).
#[derive(Clone)]
pub(crate) struct Recipe {
    kind: Kind,
    base_url: String,
    model: String,
    key_env: String,
}

impl Recipe {
    pub(crate) fn for_agent(agent: &str) -> Result<Recipe, String> {
        let config = ion_config::global().config();
        let ai = config.ai.clone();
        let own = config
            .agents
            .profiles
            .get(agent)
            .filter(|p| !p.model.trim().is_empty());
        let (provider, model, base_url, key_env) = match own {
            Some(p) => (
                if p.provider.trim().is_empty() {
                    ai.provider.clone()
                } else {
                    p.provider.trim().to_owned()
                },
                p.model.trim().to_owned(),
                if p.base_url.trim().is_empty() {
                    ai.base_url.clone()
                } else {
                    p.base_url.trim().to_owned()
                },
                p.api_key_env
                    .clone()
                    .unwrap_or_else(|| ai.api_key_env.clone()),
            ),
            None if agent == invoke::DEFAULT_AGENT => (
                ai.provider.clone(),
                ai.model.clone(),
                ai.base_url.clone(),
                ai.api_key_env.clone(),
            ),
            None => {
                return Err(format!(
                    "There's no agent called @{agent}. Give [agents.{agent}] a model in Ion's config to ask it."
                ));
            }
        };
        let kind = Kind::from_id(&provider).ok_or_else(|| {
            format!("Ion Agent can't use the {provider:?} provider. Set it up again from the command palette.")
        })?;
        if model.trim().is_empty() {
            return Err("No model is chosen yet. Set up Ion Agent to pick one.".to_owned());
        }
        Ok(Recipe {
            kind,
            base_url,
            model,
            key_env,
        })
    }

    /// Connect, with the key from the keyring or the environment.
    pub(crate) fn connect(&self) -> Result<Arc<dyn Model>, String> {
        let account = provider::key_account(self.kind, &self.base_url);
        let (key, source) = keys::lookup(account.as_deref(), &self.key_env);
        if source == keys::Source::Missing {
            return Err(format!(
                "No API key yet. Set up Ion Agent to add one, or set {} in Ion's environment.",
                self.key_env.trim()
            ));
        }
        Ok(self.kind.connect(&self.base_url, &self.model, key))
    }
}

fn host_of(url: &str) -> Option<String> {
    ion_safety::Origin::parse(url).and_then(|o| o.host().map(str::to_owned))
}

fn is_taken_over(tab: u64) -> bool {
    ion_safety::global().policy().is_taken_over(tab)
}

impl qobject::Agent {
    fn bump(mut self: Pin<&mut Self>, task: i32) {
        self.as_mut().save(task);
        let revision = self.revision.wrapping_add(1);
        self.as_mut().rust_mut().revision = revision;
        self.as_mut().revision_changed();
        self.task_changed(task);
    }

    /// Save `task`'s conversation once a question is over, if anything in
    /// it got an answer.
    fn save(mut self: Pin<&mut Self>, task: i32) {
        let mut this = self.as_mut().rust_mut();
        let Some(running) = this.tasks.get_mut(&task) else {
            return;
        };
        let exchanges = running.task.saved_exchanges();
        if exchanges.len() == running.saved {
            return;
        }
        running.saved = exchanges.len();
        if exchanges.iter().all(|e| e.answer.trim().is_empty()) {
            return;
        }
        let now = now();
        let conversation = Conversation {
            key: running.key.clone(),
            agent: running.task.agent.clone(),
            started: running.started,
            updated: now,
            url: running.asked_from.0.clone(),
            title: running.asked_from.1.clone(),
            exchanges,
        };
        history().put(conversation, now);
    }

    fn suggest(&self, input: &QString) -> QString {
        let input = input.to_string();
        if !enabled() {
            // Asking Ion Agent before it is on offers to set it up.
            let rows = match invoke::parse(&input) {
                Some(ask) if ask.agent == invoke::DEFAULT_AGENT => vec![json!({
                    "kind": "agent",
                    "title": "Set up Ion Agent to ask this",
                    "subtitle": ask.question,
                    "hint": "Enter",
                    "action": "agent",
                    "value": input,
                })],
                _ => Vec::new(),
            };
            return QString::from(Value::from(rows).to_string().as_str());
        }
        let quick = |agent: &str, typed: &str, name: &str| -> Vec<Value> {
            invoke::quick_asks(typed)
                .into_iter()
                .map(|q| {
                    json!({
                        "kind": "agent",
                        "title": q.title,
                        "subtitle": format!("@{agent} · {name}"),
                        "hint": "Enter",
                        "action": "agent",
                        "value": format!("@{agent} {}", q.question),
                    })
                })
                .collect()
        };
        let rows = if let Some(ask) = invoke::parse(&input) {
            let name = ion_safety::global().policy().display_name(&ask.agent);
            let mut rows = vec![json!({
                "kind": "agent",
                "title": format!("Ask {name}"),
                "subtitle": ask.question,
                "hint": "Enter",
                "action": "agent",
                "value": input,
            })];
            rows.extend(quick(&ask.agent, &ask.question, &name));
            rows
        } else if let Some((agent, "")) = invoke::addressed(&input) {
            // Nothing asked yet: the common asks, a keypress away.
            let name = ion_safety::global().policy().display_name(agent);
            quick(agent, "", &name)
        } else if let Some(prefix) = invoke::agent_prefix(&input) {
            askable()
                .into_iter()
                .filter(|(id, _)| id.starts_with(prefix))
                .map(|(id, name)| {
                    json!({
                        "kind": "agent",
                        "title": name,
                        "subtitle": format!("@{id} · ask about this page or get something done on it"),
                        "hint": "Tab",
                        "action": "complete",
                        "value": format!("@{id} "),
                    })
                })
                .collect()
        } else {
            Vec::new()
        };
        QString::from(Value::from(rows).to_string().as_str())
    }

    fn start(
        mut self: Pin<&mut Self>,
        input: &QString,
        tab: i32,
        url: &QString,
        title: &QString,
        selection: &QString,
    ) -> i32 {
        let Some(ask) = invoke::parse(&input.to_string()) else {
            return -1;
        };
        let Ok(tab_id) = u64::try_from(tab) else {
            return -1;
        };
        if !enabled() {
            if ask.agent == invoke::DEFAULT_AGENT {
                self.as_mut().setup_requested(input);
            }
            return -1;
        }
        let id = self.next_id + 1;
        self.as_mut().rust_mut().next_id = id;
        let context = Context {
            title: title.to_string(),
            url: url.to_string(),
            selection: selection.to_string(),
        };
        let name = ion_safety::global().policy().display_name(&ask.agent);
        let instructions = ion_config::global()
            .config()
            .agents
            .profiles
            .get(&ask.agent)
            .map(|p| p.instructions.clone())
            .unwrap_or_default();
        let task = Task::new(id as u64, &ask.agent, tab_id, &ask.question, &context)
            .with_persona(&name, &instructions);
        // Asking from a tab hands it to the agent, even if the person took
        // it back from an earlier task, and lets it read the page asked about.
        {
            let mut safety = ion_safety::global();
            safety.hand_back(tab_id);
            if let Some(site) = ion_safety::Origin::parse(&context.url) {
                safety.allow_reading_asked_page(&ask.agent, tab_id, site);
            }
        }
        let started = now();
        let key = format!("{started}-{id}");
        let running = Running::new(task, key, started, (context.url, context.title));
        self.as_mut().rust_mut().tasks.insert(id, running);
        self.as_mut().pump(id);
        id
    }

    fn follow_up(
        mut self: Pin<&mut Self>,
        task: i32,
        question: &QString,
        url: &QString,
        title: &QString,
    ) -> bool {
        let question = question.to_string();
        let question = question.trim();
        if question.is_empty() || !enabled() {
            return false;
        }
        let context = Context {
            title: title.to_string(),
            url: url.to_string(),
            selection: String::new(),
        };
        let mut tabs = None;
        if let Some(running) = self.as_mut().rust_mut().tasks.get_mut(&task)
            && running.task.follow_up(question, &context)
        {
            running.needs_setup = false;
            tabs = Some(running.tabs().collect::<Vec<u64>>());
        }
        let Some(tabs) = tabs else {
            return false;
        };
        // Asking again hands the agent its tabs again, like asking first.
        {
            let mut safety = ion_safety::global();
            for tab in tabs {
                safety.hand_back(tab);
            }
        }
        self.pump(task);
        true
    }

    /// Move `id` along until it waits on something.
    fn pump(mut self: Pin<&mut Self>, id: i32) {
        loop {
            let next = match self.as_mut().rust_mut().tasks.get_mut(&id) {
                Some(running) => running.task.advance(),
                None => return,
            };
            match next {
                Next::Model(messages) => {
                    let agent = self
                        .tasks
                        .get(&id)
                        .map(|r| r.task.agent.clone())
                        .unwrap_or_default();
                    match Recipe::for_agent(&agent) {
                        Ok(recipe) => {
                            let thread = self.qt_thread();
                            std::thread::spawn(move || {
                                let model = match recipe.connect() {
                                    Ok(model) => model,
                                    Err(error) => {
                                        let _ = thread
                                            .queue(move |obj| obj.model_done(id, Err(error), true));
                                        return;
                                    }
                                };
                                // Show the answer as it is written, a few
                                // times a second rather than per token.
                                let mut unsent = String::new();
                                let mut last = Instant::now();
                                let mut show = |piece: &str| {
                                    unsent.push_str(piece);
                                    if last.elapsed() >= Duration::from_millis(60) {
                                        let text = std::mem::take(&mut unsent);
                                        let _ = thread.queue(move |obj| obj.model_text(id, text));
                                        last = Instant::now();
                                    }
                                };
                                let reply = model.reply_streaming(&messages, &Tool::ALL, &mut show);
                                let _ = thread.queue(move |obj| obj.model_done(id, reply, false));
                            });
                        }
                        Err(error) => {
                            if let Some(running) = self.as_mut().rust_mut().tasks.get_mut(&id) {
                                running.task.model_failed(error);
                                running.needs_setup = true;
                            }
                            continue;
                        }
                    }
                    break;
                }
                Next::Tool(call, tool) => {
                    let mut requested = None;
                    if let Some(running) = self.as_mut().rust_mut().tasks.get_mut(&id) {
                        // Agents work on the tab they were asked from and
                        // the tabs they opened, nothing else.
                        let home = running.task.tab;
                        let target = match tab_argument(tool, &call.arguments) {
                            Ok(None) => Ok(home),
                            Ok(Some(tab))
                                if tab == home || running.opened.iter().any(|t| t.0 == tab) =>
                            {
                                Ok(tab)
                            }
                            Ok(Some(tab)) => Err(format!(
                                "tab {tab} isn't one you opened; use the person's tab or open_tab"
                            )),
                            Err(error) => Err(error),
                        };
                        match target {
                            Ok(target) => {
                                requested = Some((QString::from(call.id.as_str()), target));
                                running.call = Some((call, tool));
                                running.target = target;
                                running.plan = None;
                            }
                            Err(error) => running
                                .task
                                .tool_finished(&call.id, ToolOutcome::Failed { error }),
                        }
                    }
                    let Some((call_id, target)) = requested else {
                        continue;
                    };
                    self.as_mut().bump(id);
                    self.as_mut().tool_requested(
                        id,
                        &call_id,
                        &QString::from(tool.name()),
                        target as i32,
                    );
                    return;
                }
                Next::Idle | Next::Finished => break,
            }
        }
        self.bump(id);
    }

    fn model_text(mut self: Pin<&mut Self>, id: i32, text: String) {
        if let Some(running) = self.as_mut().rust_mut().tasks.get_mut(&id) {
            running.task.model_text(&text);
            self.bump(id);
        }
    }

    /// `setup` says the model couldn't be reached as configured (no key,
    /// no model), so the card offers the setup.
    fn model_done(mut self: Pin<&mut Self>, id: i32, reply: Result<Reply, String>, setup: bool) {
        if let Some(running) = self.as_mut().rust_mut().tasks.get_mut(&id) {
            match reply {
                Ok(reply) => running.task.model_replied(reply),
                Err(error) => {
                    running.needs_setup = setup;
                    running.task.model_failed(error);
                }
            }
            self.pump(id);
        }
    }

    fn task_json(&self, task: i32) -> QString {
        let Some(running) = self.tasks.get(&task) else {
            return QString::default();
        };
        let over = running.task.status().is_over();
        let mut value = running.task.to_json();
        value["agentName"] = Value::from(
            ion_safety::global()
                .policy()
                .display_name(&running.task.agent),
        );
        value["prompt"] = match &running.pending {
            Some(pending) => {
                let name = ion_safety::global()
                    .policy()
                    .display_name(&running.task.agent);
                let prompts: Vec<&Prompt> = pending.prompts.iter().map(|p| &p.1).collect();
                let (text, choices) = batch_prompt(&name, &prompts);
                let choices: Vec<Value> = choices
                    .iter()
                    .map(|(choice, label)| json!({ "id": choice.id(), "label": label }))
                    .collect();
                let detail = match running.plan.as_ref() {
                    Some(plan) if pending.prompts.len() == 1 => plan.detail.clone(),
                    _ => format!("Read {} tabs, without changing them", pending.prompts.len()),
                };
                json!({ "text": text, "detail": detail, "choices": choices })
            }
            None => Value::Null,
        };
        value["acting"] = Value::from((running.acted || !running.opened.is_empty()) && !over);
        value["takenOver"] = Value::from(!over && running.tabs().any(is_taken_over));
        value["needsSetup"] =
            Value::from(running.needs_setup && running.task.status() == Status::Failed);
        value["opened"] = Value::from(
            running
                .opened
                .iter()
                .map(|t| json!({ "tab": t.0, "title": t.1 }))
                .collect::<Vec<_>>(),
        );
        QString::from(value.to_string().as_str())
    }

    fn latest_task(&self, tab: i32) -> i32 {
        let Ok(tab) = u64::try_from(tab) else {
            return -1;
        };
        self.tasks
            .iter()
            .rev()
            .find(|(_, r)| r.tabs().any(|t| t == tab))
            .map_or(-1, |(id, _)| *id)
    }

    fn acting_on(&self, tab: i32) -> bool {
        let Ok(tab) = u64::try_from(tab) else {
            return false;
        };
        !is_taken_over(tab)
            && self.tasks.values().any(|r| {
                !r.task.status().is_over()
                    && ((r.task.tab == tab && r.acted) || r.opened.iter().any(|t| t.0 == tab))
            })
    }

    /// The running call `call` of `task`, if that is what's running, with
    /// the tab it works on.
    fn current_call(&self, task: i32, call: &str) -> Option<(ToolCall, Tool, u64, String)> {
        let running = self.tasks.get(&task)?;
        let (c, tool) = running.call.as_ref()?;
        (c.id == call).then(|| (c.clone(), *tool, running.target, running.task.agent.clone()))
    }

    fn authorize(mut self: Pin<&mut Self>, task: i32, call: &QString, url: &QString) -> QString {
        let call = call.to_string();
        let url = url.to_string();
        let Some((c, tool, tab, agent)) = self.current_call(task, &call) else {
            return QString::from("deny");
        };
        let elements = self
            .tasks
            .get(&task)
            .and_then(|r| r.elements.get(&tab).cloned())
            .unwrap_or_default();
        let payment_fields = self
            .tasks
            .get(&task)
            .is_some_and(|r| r.payment_pages.contains(&tab));
        let clicks = clicks(payment_fields);
        let planned = Use::parse(tool, &c.arguments)
            .map_err(PlanError::Mistake)
            .and_then(|u| plan(&agent, u, tab, &url, &elements, clicks));
        let planned = match planned {
            Ok(planned) => planned,
            Err(PlanError::Mistake(error)) => {
                self.finish_call(task, &call, ToolOutcome::Failed { error });
                return QString::from("deny");
            }
            Err(PlanError::NoAddress) => {
                let why = "this page has no address an agent can use".to_owned();
                self.finish_call(task, &call, ToolOutcome::Denied { why });
                return QString::from("deny");
            }
        };
        let request = planned.request.clone();
        let step = planned.step.clone();
        if let Some(running) = self.as_mut().rust_mut().tasks.get_mut(&task) {
            running.plan = Some(planned);
            running.acted |= tool.acts();
        }

        // The person has the tab: wait for them rather than fail.
        if request.tab.is_some_and(is_taken_over) {
            if let Some(running) = self.as_mut().rust_mut().tasks.get_mut(&task) {
                running.paused = Some(call);
            }
            self.bump(task);
            return QString::from("paused");
        }

        let outcome = ion_safety::global().request_agent(request);
        match outcome.verdict() {
            Verdict::Allow => {
                if let Some(running) = self.as_mut().rust_mut().tasks.get_mut(&task) {
                    running.task.step_started(step);
                }
                self.bump(task);
                QString::from("allow")
            }
            Verdict::Ask => {
                if let (Some(prompt), Some(running)) = (
                    outcome.prompt,
                    self.as_mut().rust_mut().tasks.get_mut(&task),
                ) {
                    running.task.step_started(step);
                    running.pending = Some(Pending {
                        call,
                        prompts: vec![(tab, prompt)],
                    });
                }
                self.bump(task);
                QString::from("ask")
            }
            Verdict::Deny => {
                let why = lowercase_first(&outcome.decision.reason.to_string());
                self.finish_call(task, &call, ToolOutcome::Denied { why });
                QString::from("deny")
            }
        }
    }

    fn authorize_tabs(
        mut self: Pin<&mut Self>,
        task: i32,
        call: &QString,
        tabs: &QString,
    ) -> QString {
        let call = call.to_string();
        let Some((c, tool, _, agent)) = self.current_call(task, &call) else {
            return QString::from("deny");
        };
        let wanted = match Use::parse(tool, &c.arguments) {
            Ok(Use::ReadTabs { tabs }) => tabs,
            Ok(_) => return QString::from("deny"),
            Err(error) => {
                self.finish_call(task, &call, ToolOutcome::Failed { error });
                return QString::from("deny");
            }
        };
        let open: Value = serde_json::from_str(&tabs.to_string()).unwrap_or(Value::Null);
        let url_of = |tab: u64| {
            open.as_array()?
                .iter()
                .find(|t| t["tab"].as_u64() == Some(tab))?["url"]
                .as_str()
                .map(str::to_owned)
        };
        // Each tab is its own request: the sites already allowed are read,
        // the ones that ask are asked about together.
        let mut reading = Reading::default();
        let mut prompts = Vec::new();
        for &tab in &wanted {
            let Some(url) = url_of(tab) else {
                let why = "there is no such tab; list_tabs gives their numbers".to_owned();
                reading.skipped.push((tab, why));
                continue;
            };
            let request = match plan(&agent, Use::ReadPage, tab, &url, &[], Clicks::default()) {
                Ok(planned) => planned.request,
                Err(PlanError::Mistake(why)) => {
                    reading.skipped.push((tab, why));
                    continue;
                }
                Err(PlanError::NoAddress) => {
                    let why = "its page has no address an agent can use".to_owned();
                    reading.skipped.push((tab, why));
                    continue;
                }
            };
            let outcome = ion_safety::global().request_agent(request);
            match (outcome.verdict(), outcome.prompt) {
                (Verdict::Allow, _) => reading.allowed.push(tab),
                (Verdict::Ask, Some(prompt)) => prompts.push((tab, prompt)),
                (Verdict::Ask, None) => reading.skipped.push((tab, "it wasn't allowed".to_owned())),
                (Verdict::Deny, _) => reading
                    .skipped
                    .push((tab, lowercase_first(&outcome.decision.reason.to_string()))),
            }
        }
        let count = wanted.len();
        let step = if count == 1 {
            "Reading a tab".to_owned()
        } else {
            format!("Reading {count} tabs")
        };
        let planned = Plan {
            call: Use::ReadTabs { tabs: wanted },
            request: ion_safety::AgentRequest {
                agent,
                action: ion_safety::Action::ReadPage,
                site: None,
                tab: None,
            },
            element: None,
            step: step.clone(),
            detail: format!("Read {count} of your tabs, without changing them"),
            sensitive: false,
            gate: Default::default(),
            url: String::new(),
        };
        if prompts.is_empty() && reading.allowed.is_empty() {
            let why = format!(
                "none of them can be read: {}",
                skipped_list(&reading.skipped)
            );
            self.finish_call(task, &call, ToolOutcome::Denied { why });
            return QString::from("deny");
        }
        let asks = !prompts.is_empty();
        if let Some(running) = self.as_mut().rust_mut().tasks.get_mut(&task) {
            running.task.step_started(step);
            running.plan = Some(planned);
            running.reading = Some(reading);
            if asks {
                running.pending = Some(Pending { call, prompts });
            }
        }
        self.bump(task);
        QString::from(if asks { "ask" } else { "allow" })
    }

    /// The person answered the one question for a read_tabs call's sites.
    fn answer_tabs(mut self: Pin<&mut Self>, task: i32, pending: Pending, choice: Choice) {
        let mut allowed = Vec::new();
        let mut skipped = Vec::new();
        for (tab, prompt) in &pending.prompts {
            let verdict = ion_safety::global()
                .answer(prompt, choice)
                .unwrap_or(Verdict::Deny);
            if verdict == Verdict::Allow {
                allowed.push(*tab);
            } else if choice == Choice::Deny {
                skipped.push((*tab, "you said no".to_owned()));
            } else {
                skipped.push((*tab, "agents were stopped or the tab changed".to_owned()));
            }
        }
        let mut any = false;
        if let Some(reading) = self
            .as_mut()
            .rust_mut()
            .tasks
            .get_mut(&task)
            .and_then(|r| r.reading.as_mut())
        {
            reading.allowed.extend(allowed);
            reading.skipped.extend(skipped);
            any = !reading.allowed.is_empty();
        }
        if any {
            self.as_mut().bump(task);
            self.tool_approved(task, &QString::from(pending.call.as_str()));
        } else {
            let why = if choice == Choice::Deny {
                "you said no".to_owned()
            } else {
                "agents were stopped or the tabs changed".to_owned()
            };
            self.finish_call(task, &pending.call, ToolOutcome::Denied { why });
        }
    }

    fn call_json(&self, task: i32, call: &QString) -> QString {
        let call = call.to_string();
        let Some(running) = self.tasks.get(&task) else {
            return QString::default();
        };
        let (Some((c, tool)), Some(plan)) = (&running.call, &running.plan) else {
            return QString::default();
        };
        if c.id != call {
            return QString::default();
        }
        let (element, text, url) = match &plan.call {
            Use::Click { element } => (Some(*element), None, None),
            Use::Fill { element, text } => (Some(*element), Some(text.as_str()), None),
            Use::GoTo { url } | Use::OpenTab { url } => (None, None, Some(url.as_str())),
            Use::ReadPage | Use::ListTabs | Use::ReadTabs { .. } => (None, None, None),
        };
        let tabs = running.reading.as_ref().map(|r| r.allowed.clone());
        let value = json!({
            "tool": tool.name(),
            "element": element,
            "text": text,
            "url": url,
            // New background tabs go after the task's other tabs, so they
            // sit together in the strip.
            "after": running.opened.last().map_or(running.task.tab, |t| t.0),
            // A click was approved as a click, a button press, sending the
            // form or a purchase; the page script refuses one that would do
            // more than that now (the page may have changed).
            "allowSubmit": plan.gate.submit,
            "allowButton": plan.gate.button,
            "allowPayment": plan.gate.payment,
            "pageUrl": plan.url,
            "tabs": tabs,
        });
        QString::from(value.to_string().as_str())
    }

    fn answer(mut self: Pin<&mut Self>, task: i32, choice: &QString) {
        let Some(choice) = Choice::from_id(&choice.to_string()) else {
            return;
        };
        let Some(pending) = self
            .as_mut()
            .rust_mut()
            .tasks
            .get_mut(&task)
            .and_then(|r| r.pending.take())
        else {
            return;
        };
        if self.tasks.get(&task).is_some_and(|r| r.reading.is_some()) {
            self.answer_tabs(task, pending, choice);
            return;
        }
        let Some((_, prompt)) = pending.prompts.first() else {
            return;
        };
        let verdict = ion_safety::global()
            .answer(prompt, choice)
            .unwrap_or(Verdict::Deny);
        if verdict == Verdict::Allow {
            self.as_mut().bump(task);
            self.tool_approved(task, &QString::from(pending.call.as_str()));
        } else {
            let why = if choice == Choice::Deny {
                "you said no".to_owned()
            } else {
                "agents were stopped or the tab changed".to_owned()
            };
            self.finish_call(task, &pending.call, ToolOutcome::Denied { why });
        }
    }

    fn tool_result(
        mut self: Pin<&mut Self>,
        task: i32,
        call: &QString,
        ok: bool,
        payload: &QString,
    ) {
        let call = call.to_string();
        let Some((_, _, tab, agent)) = self.current_call(task, &call) else {
            return;
        };
        let Some(planned) = self.tasks.get(&task).and_then(|r| r.plan.clone()) else {
            return;
        };
        let payload: Value = serde_json::from_str(&payload.to_string()).unwrap_or(Value::Null);
        let text = |key: &str| payload[key].as_str().unwrap_or_default().to_owned();
        let mut new_elements = None;
        let mut opened_tab = None;
        let mut logged_url = (planned.request.site.is_some()).then(|| text("url"));
        // Tabs read by read_tabs, each logged as its own read.
        let mut read_tabs: Option<Vec<(u64, String)>> = None;
        let outcome = if !ok {
            ToolOutcome::Failed {
                error: text("error"),
            }
        } else {
            match &planned.call {
                Use::ReadPage => {
                    let url = text("url");
                    let elements: Vec<Element> = payload["elements"]
                        .as_array()
                        .map(|list| list.iter().filter_map(Element::from_json).collect())
                        .unwrap_or_default();
                    let mut content = page_result(&url, &text("title"), &text("text"), &elements);
                    if self.tasks.get(&task).is_some_and(|r| r.task.tab != tab) {
                        content = format!("Tab {tab}:\n{content}");
                    }
                    new_elements = Some((elements, payload["payment"].as_bool().unwrap_or(false)));
                    ToolOutcome::Done {
                        content,
                        step: planned.done_step(host_of(&url).as_deref()),
                    }
                }
                Use::ListTabs => {
                    let tabs: Vec<TabInfo> = payload["tabs"]
                        .as_array()
                        .map(|tabs| {
                            tabs.iter()
                                .filter_map(|t| {
                                    Some(TabInfo {
                                        id: t["tabId"].as_u64()?,
                                        title: t["title"].as_str().unwrap_or_default().to_owned(),
                                        url: t["url"].as_str().unwrap_or_default().to_owned(),
                                        current: t["current"].as_bool().unwrap_or(false),
                                    })
                                })
                                .collect()
                        })
                        .unwrap_or_default();
                    ToolOutcome::Done {
                        content: tabs_result(&tabs),
                        step: planned.done_step(None),
                    }
                }
                Use::ReadTabs { .. } => {
                    let reading = self.tasks.get(&task).and_then(|r| r.reading.as_ref());
                    let allowed = reading.map(|r| r.allowed.clone()).unwrap_or_default();
                    let mut skipped = reading.map(|r| r.skipped.clone()).unwrap_or_default();
                    // Only the tabs that were allowed, whatever came back.
                    let mut pages: Vec<TabPage> = payload["pages"]
                        .as_array()
                        .map(|pages| {
                            pages
                                .iter()
                                .filter_map(|p| {
                                    let tab = p["tab"].as_u64()?;
                                    allowed.contains(&tab).then(|| TabPage {
                                        tab,
                                        url: p["url"].as_str().unwrap_or_default().to_owned(),
                                        title: p["title"].as_str().unwrap_or_default().to_owned(),
                                        text: p["text"].as_str().unwrap_or_default().to_owned(),
                                    })
                                })
                                .collect()
                        })
                        .unwrap_or_default();
                    // In the order asked for, not the order they answered.
                    if let Use::ReadTabs { tabs } = &planned.call {
                        pages.sort_by_key(|p| tabs.iter().position(|t| *t == p.tab));
                    }
                    for failed in payload["failed"].as_array().into_iter().flatten() {
                        if let Some(tab) = failed["tab"].as_u64() {
                            let why = failed["error"].as_str().unwrap_or("it couldn't be read");
                            skipped.push((tab, why.to_owned()));
                        }
                    }
                    read_tabs = Some(pages.iter().map(|p| (p.tab, p.url.clone())).collect());
                    let step = match pages.as_slice() {
                        [one] => format!(
                            "Read {}",
                            host_of(&one.url).unwrap_or_else(|| "a tab".to_owned())
                        ),
                        _ => format!("Read {} tabs", pages.len()),
                    };
                    if pages.is_empty() {
                        ToolOutcome::Failed {
                            error: format!("no tab could be read: {}", skipped_list(&skipped)),
                        }
                    } else {
                        ToolOutcome::Done {
                            content: tab_pages_result(&pages, &skipped),
                            step,
                        }
                    }
                }
                Use::Click { element } => ToolOutcome::Done {
                    content: format!(
                        "{} [{element}]. Read the page again to see what changed.",
                        planned.done_step(None)
                    ),
                    step: planned.done_step(None),
                },
                Use::Fill { element, .. } => ToolOutcome::Done {
                    content: format!("{} [{element}].", planned.done_step(None)),
                    step: planned.done_step(None),
                },
                Use::GoTo { url } => {
                    // A new page: the old numbers mean nothing there.
                    new_elements = Some((Vec::new(), false));
                    let landed = text("url");
                    logged_url = Some(url.clone());
                    ToolOutcome::Done {
                        content: format!("Opened {landed}. Use read_page to see what's there."),
                        step: planned.done_step(None),
                    }
                }
                Use::OpenTab { url } => {
                    logged_url = Some(url.clone());
                    match payload["tabId"].as_u64() {
                        Some(new_tab) => {
                            opened_tab = Some((new_tab, text("title")));
                            ToolOutcome::Done {
                                content: format!(
                                    "Opened tab {new_tab}: {}. Pass \"tab\": {new_tab} to \
                                     read_page, click, fill and go_to to work there.",
                                    text("url")
                                ),
                                step: planned.done_step(None),
                            }
                        }
                        None => ToolOutcome::Failed {
                            error: "the tab didn't open".to_owned(),
                        },
                    }
                }
            }
        };
        match read_tabs {
            Some(pages) => {
                for (read, url) in pages {
                    ion_safety::global().log_action(ion_safety::ActionRecord {
                        agent: agent.clone(),
                        action: ion_safety::Action::ReadPage,
                        url: Some(url),
                        tab: Some(read),
                        task: Some(task.to_string()),
                        ok,
                        detail: "Read the page".to_owned(),
                        sensitive: false,
                    });
                }
            }
            None => ion_safety::global().log_action(ion_safety::ActionRecord {
                agent,
                action: planned.request.action.clone(),
                url: logged_url,
                tab: Some(tab),
                task: Some(task.to_string()),
                ok,
                detail: planned.detail.clone(),
                sensitive: planned.sensitive,
            }),
        }
        if let Some(running) = self.as_mut().rust_mut().tasks.get_mut(&task) {
            if let Some((elements, payment)) = new_elements {
                running.elements.insert(tab, elements);
                if payment {
                    running.payment_pages.insert(tab);
                } else {
                    running.payment_pages.remove(&tab);
                }
            }
            if let Some(opened) = opened_tab {
                running.opened.push(opened);
            }
        }
        self.finish_call(task, &call, outcome);
    }

    fn finish_call(mut self: Pin<&mut Self>, task: i32, call: &str, outcome: ToolOutcome) {
        if let Some(running) = self.as_mut().rust_mut().tasks.get_mut(&task) {
            running.call = None;
            running.plan = None;
            running.pending = None;
            running.reading = None;
            running.paused = None;
            running.task.tool_finished(call, outcome);
        }
        self.pump(task);
    }

    fn take_over(mut self: Pin<&mut Self>, task: i32, tab: i32) {
        let Ok(tab) = u64::try_from(tab) else {
            return;
        };
        let owns = self
            .tasks
            .get(&task)
            .is_some_and(|r| r.tabs().any(|t| t == tab));
        if owns {
            ion_safety::global().take_over(tab);
            self.as_mut().bump(task);
        }
    }

    fn hand_back(mut self: Pin<&mut Self>, task: i32) {
        let Some(running) = self.tasks.get(&task) else {
            return;
        };
        let tabs: Vec<u64> = running.tabs().collect();
        let target = running.target;
        {
            let mut safety = ion_safety::global();
            for tab in tabs {
                safety.hand_back(tab);
            }
        }
        let paused = self
            .as_mut()
            .rust_mut()
            .tasks
            .get_mut(&task)
            .and_then(|r| r.paused.take());
        self.as_mut().bump(task);
        // Ask again: the page may have changed while the person had it.
        if let Some(call) = paused {
            let tool = self
                .tasks
                .get(&task)
                .and_then(|r| r.call.as_ref())
                .map(|(_, t)| *t);
            if let Some(tool) = tool {
                self.tool_requested(
                    task,
                    &QString::from(call.as_str()),
                    &QString::from(tool.name()),
                    target as i32,
                );
            }
        }
    }

    fn stop(mut self: Pin<&mut Self>, task: i32) {
        if let Some(running) = self.as_mut().rust_mut().tasks.get_mut(&task) {
            running.task.stop();
            running.call = None;
            running.plan = None;
            running.pending = None;
            running.reading = None;
            running.paused = None;
        }
        self.bump(task);
    }

    fn stop_all(mut self: Pin<&mut Self>) {
        let ids: Vec<i32> = self
            .tasks
            .iter()
            .filter(|(_, r)| !r.task.status().is_over())
            .map(|(id, _)| *id)
            .collect();
        for id in ids {
            self.as_mut().stop(id);
        }
    }

    fn answer_html(&self, markdown: &QString) -> QString {
        QString::from(ion_agent::markdown::to_html(&markdown.to_string()).as_str())
    }

    fn conversations_json(&self) -> QString {
        let open: Vec<&str> = self.tasks.values().map(|r| r.key.as_str()).collect();
        let rows: Vec<Value> = {
            let safety = ion_safety::global();
            history()
                .list()
                .iter()
                .map(|c| {
                    let first = c.exchanges.first().map_or("", |e| e.question.as_str());
                    let last = c.exchanges.last().map_or("", |e| e.question.as_str());
                    json!({
                        "key": c.key,
                        "agent": c.agent,
                        "agentName": safety.policy().display_name(&c.agent),
                        "question": first,
                        "last": last,
                        "site": site_of(&c.url),
                        "updated": c.updated,
                        "count": c.exchanges.len(),
                        "open": open.contains(&c.key.as_str()),
                    })
                })
                .collect()
        };
        QString::from(Value::from(rows).to_string().as_str())
    }

    fn reopen(mut self: Pin<&mut Self>, key: &QString, tab: i32) -> i32 {
        let key = key.to_string();
        if let Some((id, _)) = self.tasks.iter().find(|(_, r)| r.key == key) {
            return *id;
        }
        let Ok(tab) = u64::try_from(tab) else {
            return -1;
        };
        if !enabled() {
            return -1;
        }
        let Some(saved) = history().get(&key).cloned() else {
            return -1;
        };
        let id = self.next_id + 1;
        let name = ion_safety::global().policy().display_name(&saved.agent);
        let instructions = ion_config::global()
            .config()
            .agents
            .profiles
            .get(&saved.agent)
            .map(|p| p.instructions.clone())
            .unwrap_or_default();
        let Some(task) = Task::reopen(id as u64, &saved.agent, tab, &saved.exchanges) else {
            return -1;
        };
        let task = task.with_persona(&name, &instructions);
        self.as_mut().rust_mut().next_id = id;
        let running = Running::new(task, saved.key, saved.started, (saved.url, saved.title));
        self.as_mut().rust_mut().tasks.insert(id, running);
        self.bump(id);
        id
    }

    fn forget_conversation(mut self: Pin<&mut Self>, key: &QString) {
        history().forget(&key.to_string());
        // An open task keeps showing it, but isn't saved again unless asked
        // something new.
        let revision = self.revision.wrapping_add(1);
        self.as_mut().rust_mut().revision = revision;
        self.revision_changed();
    }

    fn forget_conversations(mut self: Pin<&mut Self>) {
        history().forget_all();
        let revision = self.revision.wrapping_add(1);
        self.as_mut().rust_mut().revision = revision;
        self.revision_changed();
    }

    fn dismiss(mut self: Pin<&mut Self>, task: i32) {
        let over = self
            .tasks
            .get(&task)
            .is_some_and(|r| r.task.status().is_over());
        if over {
            self.as_mut().rust_mut().tasks.remove(&task);
            self.bump(task);
        }
    }

    fn setup_json(&self) -> QString {
        let ai = ion_config::global().config().ai.clone();
        let kind = Kind::from_id(&ai.provider).unwrap_or(Kind::OpenAi);
        let presets: Vec<Value> = provider::PRESETS
            .iter()
            .map(|p| {
                json!({
                    "id": p.id,
                    "name": p.name,
                    "blurb": p.blurb,
                    "provider": p.kind.id(),
                    "baseUrl": p.base_url,
                    "model": p.model,
                    "keyEnv": p.key_env,
                    "needsKey": p.needs_key(),
                    "keyPage": p.key_page,
                    "local": p.local,
                })
            })
            .collect();
        let value = json!({
            "enabled": ai.enable,
            "preset": provider::preset_for(kind, &ai.base_url).id,
            "provider": kind.id(),
            "baseUrl": ai.base_url,
            "model": ai.model,
            "keyEnv": ai.api_key_env,
            "presets": presets,
        });
        QString::from(value.to_string().as_str())
    }

    fn test_setup(
        self: Pin<&mut Self>,
        preset: &QString,
        base_url: &QString,
        model: &QString,
        key: &QString,
    ) {
        let draft = Draft::new(preset, base_url, model, key);
        let thread = self.qt_thread();
        std::thread::spawn(move || {
            let result = draft.and_then(|d| d.test());
            let _ = thread.queue(move |mut obj| {
                let (ok, message, models) = match result {
                    Ok((message, models)) => (true, message, Value::from(models).to_string()),
                    Err(error) => (false, error, "[]".to_owned()),
                };
                obj.as_mut().setup_tested(
                    ok,
                    &QString::from(message.as_str()),
                    &QString::from(models.as_str()),
                );
            });
        });
    }

    fn save_setup(
        self: Pin<&mut Self>,
        preset: &QString,
        base_url: &QString,
        model: &QString,
        key: &QString,
    ) {
        let draft = Draft::new(preset, base_url, model, key);
        let thread = self.qt_thread();
        std::thread::spawn(move || {
            let error = draft.and_then(|d| d.save()).err().unwrap_or_default();
            let _ = thread.queue(move |mut obj| {
                let revision = obj.revision.wrapping_add(1);
                obj.as_mut().rust_mut().revision = revision;
                obj.as_mut().revision_changed();
                obj.as_mut().setup_saved(&QString::from(error.as_str()));
            });
        });
    }

    fn check_key(self: Pin<&mut Self>) {
        let ai = ion_config::global().config().ai.clone();
        let thread = self.qt_thread();
        std::thread::spawn(move || {
            let source = keys::lookup(account_for(&ai).as_deref(), &ai.api_key_env).1;
            let store = keys::store_label();
            let _ = thread.queue(move |mut obj| {
                obj.as_mut().key_checked(
                    &QString::from(source.id()),
                    &QString::from(store),
                    &QString::default(),
                );
            });
        });
    }

    fn forget_key(self: Pin<&mut Self>) {
        let ai = ion_config::global().config().ai.clone();
        let thread = self.qt_thread();
        std::thread::spawn(move || {
            let account = account_for(&ai);
            let error = account
                .as_deref()
                .map_or(Ok(()), keys::forget)
                .err()
                .unwrap_or_default();
            let source = keys::lookup(account.as_deref(), &ai.api_key_env).1;
            let store = keys::store_label();
            let _ = thread.queue(move |mut obj| {
                obj.as_mut().key_checked(
                    &QString::from(source.id()),
                    &QString::from(store),
                    &QString::from(error.as_str()),
                );
            });
        });
    }
}

/// The keyring account for the configured `[ai]` service.
fn account_for(ai: &ion_config::Ai) -> Option<String> {
    Kind::from_id(&ai.provider).and_then(|kind| provider::key_account(kind, &ai.base_url))
}

/// A setup being made in the setup dialog, before it is saved.
struct Draft {
    preset: &'static provider::Preset,
    base_url: String,
    model: String,
    key: String,
}

impl Draft {
    fn new(
        preset: &QString,
        base_url: &QString,
        model: &QString,
        key: &QString,
    ) -> Result<Draft, String> {
        let preset = provider::preset(&preset.to_string())
            .ok_or_else(|| "Pick a service first.".to_owned())?;
        let base_url = base_url.to_string().trim().trim_end_matches('/').to_owned();
        let base_url = if base_url.is_empty() {
            preset.base_url.to_owned()
        } else {
            base_url
        };
        if base_url.is_empty() {
            return Err("Enter the service's address, up to and including /v1.".to_owned());
        }
        Ok(Draft {
            preset,
            base_url,
            model: model.to_string().trim().to_owned(),
            key: key.to_string().trim().to_owned(),
        })
    }

    fn account(&self) -> Option<String> {
        provider::key_account(self.preset.kind, &self.base_url)
    }

    /// The key to use: the one typed, else the saved or environment one.
    fn key(&self) -> Result<Option<String>, String> {
        if !self.key.is_empty() {
            return Ok(Some(self.key.clone()));
        }
        match keys::lookup(self.account().as_deref(), self.preset.key_env) {
            (_, keys::Source::Missing) => Err(format!("Paste your {} API key.", self.preset.name)),
            (key, _) => Ok(key),
        }
    }

    /// Lists the service's models: a sentence on how it went, and the ids.
    fn test(&self) -> Result<(String, Vec<String>), String> {
        let key = self.key()?;
        let model = self.preset.kind.connect(&self.base_url, &self.model, key);
        let models = model.models()?;
        let message = if self.model.is_empty() || models.is_empty() || models.contains(&self.model)
        {
            if self.preset.id == "custom" {
                "Connected.".to_owned()
            } else {
                format!("Connected to {}.", self.preset.name)
            }
        } else {
            format!(
                "Connected, but {} doesn't offer {:?}. Pick one of its models.",
                self.preset.name, self.model
            )
        };
        Ok((message, models))
    }

    fn save(&self) -> Result<(), String> {
        if self.model.is_empty() {
            return Err("Pick a model.".to_owned());
        }
        if !self.key.is_empty() {
            let account = self
                .account()
                .ok_or_else(|| "The service's address isn't valid.".to_owned())?;
            keys::save(&account, &self.key)?;
        } else {
            self.key()?;
        }
        let store = ion_config::global();
        let text = |s: &str| ion_config::Value::String(s.to_owned());
        store.set("ai.provider", text(self.preset.kind.id()))?;
        store.set("ai.baseUrl", text(&self.base_url))?;
        store.set("ai.model", text(&self.model))?;
        store.set("ai.apiKeyEnv", text(self.preset.key_env))?;
        store.set("ai.enable", ion_config::Value::Boolean(true))
    }
}

fn lowercase_first(text: &str) -> String {
    let mut chars = text.chars();
    match chars.next() {
        Some(first) => first.to_lowercase().chain(chars).collect(),
        None => String::new(),
    }
}

/// "tab 3: you said no; tab 5: …", for saying why tabs weren't read.
fn skipped_list(skipped: &[(u64, String)]) -> String {
    skipped
        .iter()
        .map(|(tab, why)| format!("tab {tab}: {why}"))
        .collect::<Vec<_>>()
        .join("; ")
}
