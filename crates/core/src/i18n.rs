//! English is the source language; the key is the English text itself.
use std::collections::HashMap;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::OnceLock;

/// Interface language. English is the source; Polish and Russian are tables.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tongue {
    #[default]
    En,
    Pl,
    Ru,
}

static TONGUE: AtomicU8 = AtomicU8::new(0);

pub fn set_tongue(tongue: Tongue) {
    TONGUE.store(
        match tongue {
            Tongue::En => 0,
            Tongue::Pl => 1,
            Tongue::Ru => 2,
        },
        Ordering::Relaxed,
    );
}
pub fn tongue() -> Tongue {
    match TONGUE.load(Ordering::Relaxed) {
        1 => Tongue::Pl,
        2 => Tongue::Ru,
        _ => Tongue::En,
    }
}
pub fn set_polish(on: bool) {
    set_tongue(if on { Tongue::Pl } else { Tongue::En });
}
pub fn polish() -> bool {
    tongue() == Tongue::Pl
}
pub fn russian() -> bool {
    tongue() == Tongue::Ru
}
/// Polish and Russian write the decimal comma.
pub fn comma() -> bool {
    matches!(tongue(), Tongue::Pl | Tongue::Ru)
}

fn table(src: &'static str) -> HashMap<&'static str, &'static str> {
    src.lines().filter_map(|l| l.split_once(" = ")).collect()
}
fn polish_table() -> &'static HashMap<&'static str, &'static str> {
    static T: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    T.get_or_init(|| table(include_str!("pl.txt")))
}
fn russian_table() -> &'static HashMap<&'static str, &'static str> {
    static T: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    T.get_or_init(|| table(include_str!("ru.txt")))
}

pub fn tr(en: &'static str) -> &'static str {
    match tongue() {
        Tongue::Pl => polish_table().get(en).copied().unwrap_or(en),
        Tongue::Ru => russian_table().get(en).copied().unwrap_or(en),
        Tongue::En => en,
    }
}
pub fn known(en: &str) -> bool {
    polish_table().contains_key(en)
}
pub fn known_ru(en: &str) -> bool {
    russian_table().contains_key(en)
}

fn slavic(n: u64, forms: [&str; 3]) -> &str {
    let (d, t) = (n % 10, n % 100);
    if d == 1 && t != 11 {
        forms[0]
    } else if (2..=4).contains(&d) && !(12..=14).contains(&t) {
        forms[1]
    } else {
        forms[2]
    }
}

/// `n` of something, with Polish and Russian plural forms.
pub fn plural(n: u64, one: &str, many: &str, pl: [&str; 3], ru: [&str; 3]) -> String {
    let word = match tongue() {
        Tongue::Pl => match (n, n % 10, n % 100) {
            (1, ..) => pl[0],
            (_, 2..=4, t) if !(12..=14).contains(&t) => pl[1],
            _ => pl[2],
        },
        Tongue::Ru => slavic(n, ru),
        Tongue::En if n == 1 => one,
        Tongue::En => many,
    };
    format!("{n} {word}")
}

const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
const MONTHS_PL: [&str; 12] = ["stycznia", "lutego", "marca", "kwietnia", "maja", "czerwca", "lipca", "sierpnia", "września", "października", "listopada", "grudnia"];
const MONTHS_PL_NOM: [&str; 12] = ["Styczeń", "Luty", "Marzec", "Kwiecień", "Maj", "Czerwiec", "Lipiec", "Sierpień", "Wrzesień", "Październik", "Listopad", "Grudzień"];
const MONTHS_RU: [&str; 12] = ["января", "февраля", "марта", "апреля", "мая", "июня", "июля", "августа", "сентября", "октября", "ноября", "декабря"];
const MONTHS_RU_NOM: [&str; 12] = ["Январь", "Февраль", "Март", "Апрель", "Май", "Июнь", "Июль", "Август", "Сентябрь", "Октябрь", "Ноябрь", "Декабрь"];
const DAYS: [&str; 7] = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];
const DAYS_PL: [&str; 7] = ["poniedziałek", "wtorek", "środa", "czwartek", "piątek", "sobota", "niedziela"];
const DAYS_RU: [&str; 7] = ["понедельник", "вторник", "среда", "четверг", "пятница", "суббота", "воскресенье"];
const SHORT_PL: [&str; 7] = ["pon.", "wt.", "śr.", "czw.", "pt.", "sob.", "niedz."];
const SHORT_RU: [&str; 7] = ["пн", "вт", "ср", "чт", "пт", "сб", "вс"];

pub fn weekday(w: usize) -> &'static str {
    match tongue() {
        Tongue::Pl => DAYS_PL[w % 7],
        Tongue::Ru => DAYS_RU[w % 7],
        Tongue::En => DAYS[w % 7],
    }
}
pub fn weekday_short(w: usize) -> &'static str {
    match tongue() {
        Tongue::Pl => SHORT_PL[w % 7],
        Tongue::Ru => SHORT_RU[w % 7],
        Tongue::En => &DAYS[w % 7][..3],
    }
}
pub fn month(m: u8) -> &'static str {
    let i = (m.max(1) as usize - 1) % 12;
    match tongue() {
        Tongue::Pl => MONTHS_PL_NOM[i],
        Tongue::Ru => MONTHS_RU_NOM[i],
        Tongue::En => MONTHS[i],
    }
}
/// Polish and Russian names of days are written small, but not at the beginning of a line.
pub fn capital(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + c.as_str())
}
/// `Thursday, December 24` / `czwartek, 24 grudnia` / `четверг, 24 декабря`.
pub fn long_date(d: crate::date::Date) -> String {
    let i = (d.m.max(1) as usize - 1) % 12;
    match tongue() {
        Tongue::Pl => format!("{}, {} {}", weekday(d.weekday()), d.d, MONTHS_PL[i]),
        Tongue::Ru => format!("{}, {} {}", weekday(d.weekday()), d.d, MONTHS_RU[i]),
        Tongue::En => format!("{}, {} {}", weekday(d.weekday()), MONTHS[i], d.d),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn plurals_and_dates() {
        let p = ["plik", "pliki", "plików"];
        let r = ["файл", "файла", "файлов"];
        let f = |n| plural(n, "file", "files", p, r);
        assert_eq!((f(1), f(2)), ("1 file".into(), "2 files".into()));
        set_polish(true);
        assert_eq!((0..7).map(|d| capital(weekday(d))).collect::<String>(), "PoniedziałekWtorekŚrodaCzwartekPiątekSobotaNiedziela");
        assert_eq!([f(1), f(3), f(5), f(12), f(22)], ["1 plik", "3 pliki", "5 plików", "12 plików", "22 pliki"].map(String::from));
        assert_eq!(long_date(crate::date::Date::new(2026, 12, 24)), "czwartek, 24 grudnia");
        set_tongue(Tongue::Ru);
        assert_eq!((0..7).map(|d| capital(weekday(d))).collect::<String>(), "ПонедельникВторникСредаЧетвергПятницаСубботаВоскресенье");
        assert_eq!([f(1), f(2), f(5), f(11), f(21), f(22)], ["1 файл", "2 файла", "5 файлов", "11 файлов", "21 файл", "22 файла"].map(String::from));
        assert_eq!(long_date(crate::date::Date::new(2026, 12, 24)), "четверг, 24 декабря");
        set_tongue(Tongue::En);
        assert_eq!(long_date(crate::date::Date::new(2026, 12, 24)), "Thursday, December 24");
    }
    #[test]
    fn russian_covers_polish_keys() {
        let pl = polish_table();
        let ru = russian_table();
        let missing: Vec<_> = pl.keys().filter(|k| !ru.contains_key(*k)).copied().collect();
        let extra: Vec<_> = ru.keys().filter(|k| !pl.contains_key(*k)).copied().collect();
        assert!(missing.is_empty(), "missing in ru: {missing:?}");
        assert!(extra.is_empty(), "extra in ru: {extra:?}");
        assert_eq!(pl.len(), ru.len());
    }
}
