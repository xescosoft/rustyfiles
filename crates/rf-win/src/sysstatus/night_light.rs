//! Windows' night light: whether it is on, and the user's press that turns it on or off (this fork).
//!
//! Windows has no call for it. Its own switch writes a small record in the user's part of the registry ("CloudStore"), and the part of
//! Windows that colours the screen follows that record. The layout below is what was seen on Windows 11; a record that looks any other way is
//! never written, and then the button opens Windows' page as it did before.
//!
//! The record: a head with the time of the change (Unix seconds, seven bits a byte), the length of what follows, and that: it starts
//! with the same four bytes as the head, and the two bytes `10 00` come right after them while the night light is on.

const STORE: &str = r"Software\Microsoft\Windows\CurrentVersion\CloudStore\Store\DefaultAccount\Current";
/// The record's two names: one for the PC, and on newer versions one for each set of screens.
const STATES: [&str; 2] = ["windows.data.bluelightreduction.bluelightreductionstate", "windows.data.bluelightreduction.bluelightreductionstateperdevice"];

const MAGIC: [u8; 4] = [0x43, 0x42, 0x01, 0x00];
const BEFORE_TIME: [u8; 6] = [0x0A, 0x02, 0x01, 0x00, 0x2A, 0x06];
const AFTER_TIME: [u8; 3] = [0x2A, 0x2B, 0x0E];
const ON: [u8; 2] = [0x10, 0x00];

#[derive(Debug, Clone, PartialEq, Eq)]
struct Record {
    /// When it was last changed.
    time: u64,
    on: bool,
    /// What follows the mark of being on.
    rest: Vec<u8>,
    /// The bytes after the counted part.
    tail: Vec<u8>,
}

fn read_number(data: &[u8]) -> Option<(u64, &[u8])> {
    let mut out = 0u64;
    for (i, b) in data.iter().enumerate().take(9) {
        out |= u64::from(b & 0x7F) << (7 * i);
        if b & 0x80 == 0 {
            return Some((out, &data[i + 1..]));
        }
    }
    None
}

fn write_number(mut n: u64, out: &mut Vec<u8>) {
    while n >= 0x80 {
        out.push(n as u8 | 0x80);
        n >>= 7;
    }
    out.push(n as u8);
}

impl Record {
    fn parse(data: &[u8]) -> Option<Record> {
        let data = data.strip_prefix(&MAGIC)?.strip_prefix(&BEFORE_TIME)?;
        let (time, data) = read_number(data)?;
        let (len, data) = read_number(data.strip_prefix(&AFTER_TIME)?)?;
        let (body, tail) = data.split_at_checked(usize::try_from(len).ok()?)?;
        let body = body.strip_prefix(&MAGIC)?;
        let (on, rest) = match body.strip_prefix(&ON) {
            Some(rest) => (true, rest),
            None => (false, body),
        };
        // (nothing but zeros closes it, and something is in it)
        (!rest.is_empty() && tail.iter().all(|b| *b == 0)).then(|| Record { time, on, rest: rest.to_vec(), tail: tail.to_vec() })
    }

    fn bytes(&self) -> Vec<u8> {
        let mut body = MAGIC.to_vec();
        if self.on {
            body.extend(ON);
        }
        body.extend(&self.rest);
        let mut out = MAGIC.to_vec();
        out.extend(BEFORE_TIME);
        write_number(self.time, &mut out);
        out.extend(AFTER_TIME);
        write_number(body.len() as u64, &mut out);
        out.extend(body);
        out.extend(&self.tail);
        out
    }

    /// Turned to `on` at `now`. (Windows takes only a record that is newer than the one it knows.)
    fn turned(&self, on: bool, now: u64) -> Record {
        Record { on, time: now.max(self.time + 1), ..self.clone() }
    }
}

/// Every record there is, with the key it is in.
fn records() -> Vec<(String, Record)> {
    let Ok(store) = windows_registry::CURRENT_USER.open(STORE) else { return Vec::new() };
    let Ok(names) = store.keys() else { return Vec::new() };
    names
        .filter_map(|name| {
            let state = STATES.into_iter().find(|s| name.rsplit('$').next() == Some(*s))?;
            let path = format!(r"{STORE}\{name}\{state}");
            let data = windows_registry::CURRENT_USER.open(&path).ok()?.get_value("Data").ok()?;
            Record::parse(&data).map(|r| (path, r))
        })
        .collect()
}

/// What the newest record says.
fn newest(records: &[(String, Record)]) -> Option<bool> {
    records.iter().max_by_key(|(_, r)| r.time).map(|(_, r)| r.on)
}

/// Whether the night light is on. `None`: Windows does not say it in a way that is known here. Reads the registry: not for the
/// interface's thread.
pub fn is_on() -> Option<bool> {
    newest(&records())
}

/// The user pressed the button. Returns at once.
pub fn set(on: bool) {
    let spawned = std::thread::Builder::new().name("rf-night-light".into()).spawn(move || {
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
        for (path, record) in records() {
            let data = record.turned(on, now).bytes();
            let written = windows_registry::CURRENT_USER.options().write().open(&path).and_then(|k| k.set_bytes("Data", windows_registry::Type::Bytes, &data));
            if let Err(e) = written {
                log::warn!("night light: the record was not written: {e}");
            }
        }
    });
    if let Err(e) = spawned {
        log::warn!("night light: the thread did not start: {e}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// As Windows 11 wrote them, on.
    const PC: [u8; 43] = [
        0x43, 0x42, 0x01, 0x00, 0x0A, 0x02, 0x01, 0x00, 0x2A, 0x06, 0x87, 0xC6, 0xF1, 0xD7, 0x06, 0x2A, 0x2B, 0x0E, 0x15, 0x43, 0x42, 0x01, 0x00, 0x10, 0x00, 0xD0, 0x0A, 0x02, 0xC6, 0x14, 0xBB, 0xA6, 0xEB,
        0x89, 0xF0, 0xD3, 0xDD, 0xEE, 0x01, 0x00, 0x00, 0x00, 0x00,
    ];

    fn screens() -> Vec<u8> {
        let mut v = PC.to_vec();
        v[18] = 0x16;
        v.insert(39, 0x01);
        v
    }

    #[test]
    fn a_record_is_read_and_written_back_the_same() {
        for data in [PC.to_vec(), screens()] {
            let r = Record::parse(&data).unwrap();
            assert!(r.on);
            assert_eq!(r.bytes(), data);
        }
    }

    #[test]
    fn a_press_changes_the_mark_the_length_and_the_time() {
        let on = Record::parse(&PC).unwrap();
        let off = on.turned(false, on.time + 60).bytes();
        assert_eq!((off.len(), off[18]), (PC.len() - 2, 0x13));
        let read = Record::parse(&off).unwrap();
        assert!(!read.on && read.time == on.time + 60 && read.rest == on.rest);
        // and back again
        assert_eq!(Record { time: on.time, ..read.turned(true, 0) }.bytes(), PC);
        assert_eq!(read.turned(true, 0).time, read.time + 1, "a clock set back still gives a newer record");
    }

    #[test]
    fn what_is_not_known_is_left_alone() {
        assert_eq!(Record::parse(&[]), None);
        assert_eq!(Record::parse(&PC[..30]), None, "cut short");
        for at in [0, 5, 15, 19] {
            let mut other = PC;
            other[at] ^= 0x40;
            assert_eq!(Record::parse(&other), None, "byte {at}");
        }
        let mut more = PC;
        more[42] = 7;
        assert_eq!(Record::parse(&more), None, "something after it");
    }

    #[test]
    fn the_newest_record_counts() {
        let on = Record::parse(&PC).unwrap();
        let off = on.turned(false, on.time + 5);
        assert_eq!(newest(&[(String::new(), on.clone()), (String::new(), off)]), Some(false));
        assert_eq!(newest(&[(String::new(), on)]), Some(true));
        assert_eq!(newest(&[]), None);
    }
}
