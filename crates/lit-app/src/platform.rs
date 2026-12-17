//! Everything that touches the device: sound, saving and the clock.
//!
//! All of it goes through the web view, which every Dioxus target has, so the
//! rest of the app does not know which platform it is on.

use dioxus::prelude::*;
use lit_core::{
    family::Family,
    letters::LETTERS,
    progress::{Clock, Progress},
    stories,
    words::WORDS,
};
use web_time::{SystemTime, UNIX_EPOCH};

const VOICE: Asset = asset!("/assets/voice", AssetOptions::folder());
/// Wiz's own speech model, made by `scripts/ear/build.mjs`.
const EAR: Asset = asset!("/assets/ear", AssetOptions::folder());
/// Every spoken prompt, so that all of them are stored for offline use.
const PROMPTS: [&str; 22] = [
    "say_hello",
    "say_colour",
    "say_find",
    "say_find_sound",
    "say_draw",
    "say_name_it",
    "say_say_sound",
    "say_starts_with",
    "say_blend",
    "say_read",
    "say_read_aloud",
    "say_spell",
    "say_this_is",
    "say_it_says",
    "say_yes",
    "say_great",
    "say_try_again",
    "say_look",
    "say_story",
    "say_the_end",
    "say_rest",
    "say_done",
];
const SAVE_KEY: &str = "lit-progress";
const COLOUR_KEY: &str = "lit-colour";
const FAMILY_KEY: &str = "lit-family";

/// Plays clips one after another, stopping anything already playing.
pub fn say<S: AsRef<str>>(clips: impl IntoIterator<Item = S>) {
    let urls: Vec<String> = clips
        .into_iter()
        .map(|c| format!("{VOICE}/{}.mp3", c.as_ref()))
        .collect();
    let urls = serde_json::to_string(&urls).unwrap_or_default();
    document::eval(&format!(
        r"
        window.litVoice?.pause();
        const turn = (window.litTurn = (window.litTurn ?? 0) + 1);
        for (const url of {urls}) {{
            if (window.litTurn !== turn) break;
            // Fetched whole, because browsers ask for audio in pieces and an
            // offline copy can only answer with all of it.
            const sound = await fetch(url).then((r) => r.blob()).catch(() => null);
            if (!sound || window.litTurn !== turn) continue;
            const clip = (window.litVoice = new Audio(URL.createObjectURL(sound)));
            await new Promise((next) => {{
                clip.onended = clip.onerror = clip.onpause = next;
                clip.play().catch(next);
            }});
            // Not at once: a clip stopped early may still be loading.
            setTimeout(() => URL.revokeObjectURL(clip.src), 10000);
        }}
        "
    ));
}

/// Lets something be seen before moving on.
pub async fn wait(ms: u32) {
    let script = format!("await new Promise((r) => setTimeout(r, {ms})); return true;");
    let _ = document::eval(&script).join::<bool>().await;
}

/// What the microphone picked up. There is deliberately no "wrong".
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Deserialize)]
pub enum Heard {
    /// One of the expected words.
    Right,
    /// A voice, but nothing we can be sure of.
    Voice,
    Nothing,
    /// No microphone, or no permission to use it.
    Unavailable,
}

/// Whether this device has a recogniser that promises to work without a server:
/// `yes`, `no`, or `asking`. Some browsers crash when asked, so a leftover
/// `asking` means never to ask again.
const RECOGNISER_KEY: &str = "lit-recogniser";

/// `yes` once a grown-up has chosen Wiz's own speech model. Kept apart from the
/// setting above, so that a leftover `asking` is never forgotten.
const MODEL_KEY: &str = "lit-model";

/// Starts Wiz's speech model, unless it is already running.
fn wake_wiz() -> String {
    format!("(window.litWiz ??= ({})('{EAR}'))", include_str!("ear.js"))
}

/// Gets ready to listen before being asked, as the model takes a moment to start.
pub fn expect_speech() {
    let wake = wake_wiz();
    document::eval(&format!(
        "if (localStorage.getItem('{MODEL_KEY}') === 'yes') {wake}.ready();"
    ));
}

/// Listens until the child has spoken, for a few seconds at most. Sound stays in
/// memory, and is dropped as soon as it has been looked at.
///
/// The first of the `expected` words is the one Wiz's own model listens for. The
/// rest are other ways a general recogniser may write it down. Being `patient`
/// allows for longer pauses.
pub async fn listen(expected: &[String], patient: bool) -> Heard {
    let words = serde_json::to_string(expected).unwrap_or_default();
    let wake = wake_wiz();
    let (longest, pause) = if patient {
        (12_000, 1_600)
    } else {
        (7_000, 700)
    };
    let script = format!(
        r"
        window.litVoice?.pause();
        window.litTurn = (window.litTurn ?? 0) + 1;
        const turn = (window.litEar = (window.litEar ?? 0) + 1);
        const words = {words};
        let mic;
        try {{ mic = await navigator.mediaDevices.getUserMedia({{ audio: true }}); }}
        catch {{ return 'Unavailable'; }}
        const wiz = words.length && localStorage.getItem('{MODEL_KEY}') === 'yes' ? {wake} : null;
        const ctx = wiz ? new AudioContext({{ sampleRate: wiz.RATE }}) : new AudioContext();
        let recogniser, right = false;
        try {{
            await ctx.resume();
            const SR = window.SpeechRecognition ?? window.webkitSpeechRecognition;
            if (!wiz && words.length && SR && localStorage.getItem('{RECOGNISER_KEY}') === 'yes') {{
                recogniser = new SR();
                // Without this the browser may send the child's voice to a server.
                recogniser.processLocally = true;
                recogniser.lang = 'en-US';
                recogniser.interimResults = true;
                recogniser.maxAlternatives = 5;
                recogniser.onresult = (e) => {{
                    for (const result of e.results) for (const guess of result) {{
                        const said = guess.transcript.toLowerCase().replace(/[^a-z ]/g, '').trim();
                        if (words.includes(said)) right = true;
                    }}
                }};
                try {{ recogniser.start(); }} catch {{ recogniser = null; }}
            }}
            const meter = ctx.createAnalyser();
            const source = ctx.createMediaStreamSource(mic);
            source.connect(meter);
            const tape = await wiz?.record(source);
            const wave = new Float32Array(meter.fftSize);
            const STEP = 40;
            let room = 1, voiced = 0, quiet = 0;
            for (let ms = 0; ms < {longest} && window.litEar === turn; ms += STEP) {{
                await new Promise((r) => setTimeout(r, STEP));
                if (right) return 'Right';
                meter.getFloatTimeDomainData(wave);
                const level = Math.sqrt(wave.reduce((t, x) => t + x * x, 0) / wave.length);
                // The quietest moment so far is taken to be the room itself.
                room = Math.min(room, Math.max(level, 0.002));
                if (ms < 200) continue;
                if (level > Math.max(room * 4, 0.012)) {{
                    if (!voiced) tape?.mark();
                    voiced += STEP;
                    quiet = 0;
                }}
                else quiet += STEP;
                // A recogniser needs a moment longer to make up its mind.
                if (voiced >= 120 && quiet >= (recogniser ? Math.max(1800, {pause}) : {pause})) break;
            }}
            if (tape && voiced >= 120 && window.litEar === turn) {{
                mic.getTracks().forEach((t) => t.stop());
                right = await wiz.hears(tape.sound(), words[0]);
            }}
            return right ? 'Right' : voiced >= 120 ? 'Voice' : 'Nothing';
        }} finally {{
            recogniser?.abort();
            mic.getTracks().forEach((t) => t.stop());
            ctx.close();
        }}
        "
    );
    document::eval(&script)
        .join::<Heard>()
        .await
        .unwrap_or(Heard::Unavailable)
}

pub fn stop_listening() {
    document::eval("window.litEar = (window.litEar ?? 0) + 1;");
}

/// Asks for the microphone while a grown-up is there to agree. Returns whether it
/// may be used, and whether letter names can be recognised on this device.
pub async fn prepare_listening() -> (bool, bool) {
    let script = format!(
        r"
        const SR = window.SpeechRecognition ?? window.webkitSpeechRecognition;
        const asked = (v) => localStorage.setItem('{RECOGNISER_KEY}', v);
        let names = false;
        if (SR && 'processLocally' in SR.prototype && SR.available
            && localStorage.getItem('{RECOGNISER_KEY}') !== 'asking') {{
            const pack = {{ langs: ['en-US'], processLocally: true }};
            asked('asking');
            const local = await SR.available(pack).catch(() => 'unavailable');
            names = local === 'available' || (local.startsWith('download')
                && await SR.install(pack).catch(() => false));
            asked(names ? 'yes' : 'no');
        }}
        const mic = await navigator.mediaDevices?.getUserMedia({{ audio: true }}).catch(() => null);
        mic?.getTracks().forEach((t) => t.stop());
        return [Boolean(mic), names];
        "
    );
    document::eval(&script).join().await.unwrap_or_default()
}

/// What Wiz's own model made of the last thing it heard.
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct LastHeard {
    /// Every word it made out.
    pub heard: Vec<String>,
    /// From the end of speaking to the answer.
    pub ms: f64,
    /// `starting` or `thinking`, if it ran out of time for either.
    pub late: Option<String>,
    /// It could not run at all.
    pub failed: bool,
    /// How long the model took to start, once it had.
    pub started_in: Option<f64>,
}

/// Listens once with Wiz's own model, and says what it made of it.
pub async fn test_listening() -> (Heard, Option<LastHeard>) {
    let heard = listen(&["?".to_owned()], true).await;
    let script = "const w = window.litWiz; const l = w?.last();
        return l ? { ...l, started_in: w.startedIn() } : null;";
    let last = document::eval(script).join().await.unwrap_or_default();
    (heard, last)
}

/// Chooses or drops Wiz's own speech model.
pub fn use_model(on: bool) {
    let value = if on { "yes" } else { "no" };
    document::eval(&format!("localStorage.setItem('{MODEL_KEY}', '{value}');"));
}

pub async fn uses_model() -> bool {
    let script = format!("return localStorage.getItem('{MODEL_KEY}') === 'yes';");
    document::eval(&script).join().await.unwrap_or_default()
}

/// Like `prepare_listening`, for Wiz's own speech model.
pub async fn prepare_model() -> (bool, bool) {
    let wake = wake_wiz();
    let script = format!(
        r"
        const mic = await navigator.mediaDevices?.getUserMedia({{ audio: true }}).catch(() => null);
        if (!mic) return [false, false];
        const wiz = {wake};
        const ctx = new AudioContext({{ sampleRate: wiz.RATE }});
        try {{
            // Some browsers will not change the microphone to the model's rate.
            await wiz.record(ctx.createMediaStreamSource(mic));
            return [true, await wiz.ready()];
        }} catch {{
            return [true, false];
        }} finally {{
            mic.getTracks().forEach((t) => t.stop());
            ctx.close();
        }}
        "
    );
    document::eval(&script).join().await.unwrap_or_default()
}

/// On the web, stores the app and every clip so it works with no connection.
/// Installed apps already have everything.
pub fn keep_offline() {
    if !cfg!(feature = "web") {
        return;
    }
    let letters = LETTERS.iter().flat_map(|l| {
        [
            format!("name_{}", l.ch),
            format!("sound_{}", l.ch),
            format!("word_{}", l.keyword),
        ]
    });
    let words = WORDS
        .iter()
        .flat_map(|w| [format!("word_{}", w.text), format!("slow_{}", w.text)]);
    let prompts = PROMPTS.iter().map(|p| (*p).to_owned());
    let clips: Vec<String> = letters
        .chain(words)
        .chain(prompts)
        .chain(stories::clips())
        .map(|c| format!("{VOICE}/{c}.mp3"))
        .collect();
    let clips = serde_json::to_string(&clips).unwrap_or_default();
    document::eval(&format!(
        r"
        if (!('serviceWorker' in navigator)) return;
        await navigator.serviceWorker.register('/offline.js');
        const worker = (await navigator.serviceWorker.ready).active;
        const loaded = performance.getEntriesByType('resource').map((r) => r.name);
        const ear = localStorage.getItem('{MODEL_KEY}') === 'yes'
            ? ['vosk.wasm', 'model.bin', 'worker.js'].map((f) => '{EAR}/' + f) : [];
        worker.postMessage([location.href, ...loaded, ...{clips}, ...ear]);
        "
    ));
}

/// What the device remembers from last time.
pub struct Saved {
    pub progress: Progress,
    pub offset_mins: i32,
    /// The favourite colour, once one has been chosen.
    pub colour: Option<String>,
    /// Missing until a grown-up has set the app up.
    pub family: Option<Family>,
}

pub async fn load() -> Saved {
    let script = format!(
        "return [localStorage.getItem('{SAVE_KEY}') ?? '', -new Date().getTimezoneOffset(),
            localStorage.getItem('{COLOUR_KEY}'), localStorage.getItem('{FAMILY_KEY}') ?? ''];"
    );
    let (text, offset_mins, colour, family) = document::eval(&script)
        .join::<(String, i32, Option<String>, String)>()
        .await
        .unwrap_or_default();
    Saved {
        progress: serde_json::from_str(&text).unwrap_or_default(),
        offset_mins,
        colour,
        family: serde_json::from_str(&family).ok().filter(Family::complete),
    }
}

pub fn save_colour(hex: &str) {
    let hex = serde_json::to_string(hex).unwrap_or_default();
    document::eval(&format!("localStorage.setItem('{COLOUR_KEY}', {hex});"));
}

pub fn save(progress: &Progress) {
    store(SAVE_KEY, progress);
}

pub fn save_family(family: &Family) {
    store(FAMILY_KEY, family);
}

fn store(key: &str, value: &impl serde::Serialize) {
    let text = serde_json::to_string(value).unwrap_or_default();
    // Encoded twice: once as the saved text, once as a JavaScript string.
    let text = serde_json::to_string(&text).unwrap_or_default();
    document::eval(&format!("localStorage.setItem('{key}', {text});"));
}

pub fn clock(offset_mins: i32) -> Clock {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    Clock {
        unix_secs: i64::try_from(secs).unwrap_or_default(),
        offset_mins,
    }
}
