//! Captures the daemon's log lines for tests that assert on what was logged.

/// `log::set_logger` takes one logger per process, so the first test to need it installs
/// the capture and every later caller reuses it; tests filter by a label unique to them,
/// so parallel tests cannot see each other's lines.
static RECORDS: std::sync::Mutex<Vec<(log::Level, String)>> = std::sync::Mutex::new(Vec::new());

struct LogCapture;

impl log::Log for LogCapture {
    fn enabled(&self, _metadata: &log::Metadata) -> bool {
        true
    }

    fn log(&self, record: &log::Record) {
        let mut records = RECORDS.lock().expect("test log store");
        records.push((record.level(), format!("{}", record.args())));
    }

    fn flush(&self) {}
}

pub(crate) fn install() {
    static CAPTURE: LogCapture = LogCapture;
    // A second install reports `SetLoggerError`; the first install's store is the shared one.
    let _ = log::set_logger(&CAPTURE);
    log::set_max_level(log::LevelFilter::Debug);
}

/// The captured lines containing `needle`, at any level, in the order they were logged.
pub(crate) fn records_containing(needle: &str) -> Vec<(log::Level, String)> {
    RECORDS
        .lock()
        .expect("test log store")
        .iter()
        .filter(|(_, message)| message.contains(needle))
        .cloned()
        .collect()
}
