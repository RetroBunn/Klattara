//! Klattara as a standalone library with a C interface (klattara.dll), for
//! any program that wants to speak with it directly. See klattara.h.
//!
//! Every entry point catches internal errors, so a bug in the engine
//! returns an error code instead of bringing down the host program, which
//! for a screen reader would mean silence.
//!
//! An engine may be used from any thread, but from one thread at a time.

use engine::{Gender, Reading, VOICES, Voice, VoiceDef, speak_with, transcribe};
use std::ffi::{CStr, CString, c_char, c_int, c_void};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::OnceLock;

/// Success.
pub const KLATTARA_OK: c_int = 0;
/// Speaking stopped early because the audio callback asked it to.
pub const KLATTARA_STOPPED: c_int = 1;
/// A null pointer, a value out of range, or invalid phonetic input.
pub const KLATTARA_INVALID: c_int = -1;
/// An internal error. Please report it.
pub const KLATTARA_INTERNAL_ERROR: c_int = -2;

/// Read the input as ordinary text.
pub const KLATTARA_READ_TEXT: c_int = 0;
/// Spell the input character by character.
pub const KLATTARA_READ_SPELLED: c_int = 1;
/// Read the input as bracketed ARPAbet, such as "[HH AH0 L OW1]".
pub const KLATTARA_READ_PHONEMES: c_int = 2;

/// The male model of the vocal tract.
pub const KLATTARA_MALE: c_int = 0;
/// The female model of the vocal tract.
pub const KLATTARA_FEMALE: c_int = 1;

/// Receives audio: `count` signed 16-bit mono samples. Returns 0 to go on,
/// or anything else to stop speaking at once.
pub type AudioCallback = Option<unsafe extern "C" fn(user: *mut c_void, samples: *const i16, count: c_int) -> c_int>;

/// A speech engine: a sample rate and the voice settings.
pub struct KlattaraEngine {
    sample_rate: u32,
    voice: Voice,
}

/// Runs `body`, turning a panic into `fallback`.
fn guard<T>(fallback: T, body: impl FnOnce() -> T) -> T {
    catch_unwind(AssertUnwindSafe(body)).unwrap_or(fallback)
}

/// The library version from Cargo.toml, such as "1.9.7", ending in a null.
const VERSION: &CStr = match CStr::from_bytes_with_nul(concat!(env!("CARGO_PKG_VERSION"), "\0").as_bytes()) {
    Ok(version) => version,
    Err(_) => panic!("the version contains a null"),
};

/// The library version, as a constant string such as "1.9.7".
#[unsafe(no_mangle)]
pub extern "C" fn klattara_version() -> *const c_char {
    VERSION.as_ptr()
}

/// Creates an engine producing audio at `sample_rate` Hz (8000 to 96000;
/// 22050 is recommended). Returns null if the rate is out of range.
#[unsafe(no_mangle)]
pub extern "C" fn klattara_create(sample_rate: c_int) -> *mut KlattaraEngine {
    guard(std::ptr::null_mut(), || {
        if !(8000..=96000).contains(&sample_rate) {
            return std::ptr::null_mut();
        }
        Box::into_raw(Box::new(KlattaraEngine { sample_rate: sample_rate as u32, voice: Voice::default() }))
    })
}

/// Frees an engine. Null is ignored.
///
/// # Safety
/// `engine` must come from [`klattara_create`] and not be used afterwards.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn klattara_destroy(engine: *mut KlattaraEngine) {
    if !engine.is_null() {
        // SAFETY: the caller passes a pointer from klattara_create, once.
        guard((), || drop(unsafe { Box::from_raw(engine) }));
    }
}

/// The definition of voice `index`, counting from 0.
fn voice_def(index: c_int) -> Option<&'static VoiceDef> {
    VOICES.get(usize::try_from(index).ok()?)
}

/// How many voices there are.
#[unsafe(no_mangle)]
pub extern "C" fn klattara_voice_count() -> c_int {
    VOICES.len() as c_int
}

/// The name of voice `index`, counting from 0, as a constant string, or null
/// if there is no such voice.
#[unsafe(no_mangle)]
pub extern "C" fn klattara_voice_name(index: c_int) -> *const c_char {
    static NAMES: OnceLock<Vec<CString>> = OnceLock::new();
    guard(std::ptr::null(), || {
        let names = NAMES.get_or_init(|| VOICES.iter().map(|v| CString::new(v.name).unwrap_or_default()).collect());
        usize::try_from(index).ok().and_then(|i| names.get(i)).map_or(std::ptr::null(), |name| name.as_ptr())
    })
}

/// The full name of voice `index`, for showing to people, as a constant string, or
/// null if there is no such voice.
#[unsafe(no_mangle)]
pub extern "C" fn klattara_voice_full_name(index: c_int) -> *const c_char {
    static NAMES: OnceLock<Vec<CString>> = OnceLock::new();
    guard(std::ptr::null(), || {
        let names =
            NAMES.get_or_init(|| VOICES.iter().map(|v| CString::new(v.full_name).unwrap_or_default()).collect());
        usize::try_from(index).ok().and_then(|i| names.get(i)).map_or(std::ptr::null(), |name| name.as_ptr())
    })
}

/// The base pitch of voice `index` in Hz, or 0 if there is no such voice.
#[unsafe(no_mangle)]
pub extern "C" fn klattara_voice_pitch(index: c_int) -> f64 {
    voice_def(index).map_or(0.0, |voice| voice.pitch)
}

/// The inflection of voice `index`, or -1 if there is no such voice.
#[unsafe(no_mangle)]
pub extern "C" fn klattara_voice_inflection(index: c_int) -> f64 {
    voice_def(index).map_or(-1.0, |voice| voice.inflection)
}

/// The gender of voice `index`, KLATTARA_MALE or KLATTARA_FEMALE, or
/// KLATTARA_INVALID if there is no such voice.
#[unsafe(no_mangle)]
pub extern "C" fn klattara_voice_gender(index: c_int) -> c_int {
    voice_def(index).map_or(KLATTARA_INVALID, |voice| match voice.gender {
        Gender::Male => KLATTARA_MALE,
        Gender::Female => KLATTARA_FEMALE,
    })
}

/// Changes to voice `index`, counting from 0: its gender, pitch, inflection and
/// voice quality. Rate, volume and how text is read stay as they are.
///
/// # Safety
/// `engine` must be null or a live engine from [`klattara_create`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn klattara_set_voice(engine: *mut KlattaraEngine, index: c_int) -> c_int {
    // SAFETY: the caller passes null or a live engine.
    let Some(engine) = (unsafe { engine.as_mut() }) else { return KLATTARA_INVALID };
    let Some(def) = voice_def(index) else { return KLATTARA_INVALID };
    engine.voice.take_on(def);
    KLATTARA_OK
}

/// Sets which model of the vocal tract the current voice uses, KLATTARA_MALE or
/// KLATTARA_FEMALE, for making a voice of your own. Nothing else changes, so
/// set the pitch as well.
///
/// # Safety
/// `engine` must be null or a live engine from [`klattara_create`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn klattara_set_gender(engine: *mut KlattaraEngine, gender: c_int) -> c_int {
    // SAFETY: the caller passes null or a live engine.
    let Some(engine) = (unsafe { engine.as_mut() }) else { return KLATTARA_INVALID };
    engine.voice.gender = match gender {
        KLATTARA_MALE => Gender::Male,
        KLATTARA_FEMALE => Gender::Female,
        _ => return KLATTARA_INVALID,
    };
    KLATTARA_OK
}

/// Applies `change` to the engine's voice if `value` is in `range`.
///
/// # Safety
/// `engine` must be null or a live engine from [`klattara_create`].
unsafe fn set(
    engine: *mut KlattaraEngine,
    value: f64,
    range: std::ops::RangeInclusive<f64>,
    change: fn(&mut Voice, f64),
) -> c_int {
    // SAFETY: the caller passes null or a live engine.
    let Some(engine) = (unsafe { engine.as_mut() }) else { return KLATTARA_INVALID };
    if !range.contains(&value) {
        return KLATTARA_INVALID;
    }
    guard(KLATTARA_INTERNAL_ERROR, || {
        change(&mut engine.voice, value);
        KLATTARA_OK
    })
}

/// Sets the speaking rate: 1.0 is about 200 words per minute, 2.0 twice as
/// fast. Valid from about 0.2 to 8.5 (30 to 1920 words per minute).
///
/// # Safety
/// `engine` must be null or a live engine from [`klattara_create`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn klattara_set_rate(engine: *mut KlattaraEngine, rate: f64) -> c_int {
    unsafe { set(engine, rate, engine::SLOWEST_RATE..=engine::FASTEST_RATE, |voice, value| voice.rate = value) }
}

/// Sets the base pitch in Hz, from 40 to 550. Each voice has its own default,
/// 110 for the first.
///
/// # Safety
/// `engine` must be null or a live engine from [`klattara_create`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn klattara_set_pitch(engine: *mut KlattaraEngine, hz: f64) -> c_int {
    unsafe { set(engine, hz, 40.0..=550.0, |voice, value| voice.pitch = value) }
}

/// Sets how much the pitch moves: 0 is monotone, 1 normal, up to 2.5.
///
/// # Safety
/// `engine` must be null or a live engine from [`klattara_create`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn klattara_set_inflection(engine: *mut KlattaraEngine, inflection: f64) -> c_int {
    unsafe { set(engine, inflection, 0.0..=2.5, |voice, value| voice.inflection = value) }
}

/// Sets the volume: 0 is silent, 1 normal, up to 2.
///
/// # Safety
/// `engine` must be null or a live engine from [`klattara_create`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn klattara_set_volume(engine: *mut KlattaraEngine, volume: f64) -> c_int {
    unsafe { set(engine, volume, 0.0..=2.0, |voice, value| voice.volume = value) }
}

/// Sets whether abbreviations in text are read in full: nonzero (the
/// default) reads "Dr." as "doctor" and "Calif." as "California"; zero reads
/// them as written, "D R".
///
/// # Safety
/// `engine` must be null or a live engine from [`klattara_create`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn klattara_set_abbreviations(engine: *mut KlattaraEngine, expand: c_int) -> c_int {
    // SAFETY: the caller passes null or a live engine.
    let Some(engine) = (unsafe { engine.as_mut() }) else { return KLATTARA_INVALID };
    engine.voice.expand_abbreviations = expand != 0;
    KLATTARA_OK
}

/// Sets whether long stretches of text without punctuation are broken into
/// phrases, each with its own pitch contour and no pause, like Eloquence's
/// phrase prediction: nonzero turns it on; zero, the default, turns it off.
///
/// # Safety
/// `engine` must be null or a live engine from [`klattara_create`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn klattara_set_phrase_prediction(engine: *mut KlattaraEngine, predict: c_int) -> c_int {
    // SAFETY: the caller passes null or a live engine.
    let Some(engine) = (unsafe { engine.as_mut() }) else { return KLATTARA_INVALID };
    engine.voice.phrase_prediction = predict != 0;
    KLATTARA_OK
}

/// Speaks UTF-8 `input`, passing the audio to `callback` in chunks as it is
/// made, with `user` passed back unchanged. `reading` is one of the
/// KLATTARA_READ_ constants. Returns KLATTARA_OK when finished,
/// KLATTARA_STOPPED if the callback stopped it, or an error.
///
/// In ordinary text, `[:phone klattara enable]` turns on phoneme input, and
/// `[:phone klattara disable]` turns it off, on this engine until it is changed.
/// While it is on, a bracket of valid ARPAbet is spoken as one word. A program
/// that reads text it doesn't control should remove `[:` from it first.
///
/// Phonetic input can be sung, and commands in text can change or customize the
/// voice. A mistake in a command or a phoneme is spoken aloud, rather than returned as
/// an error: see the notes in klattara.h. Only `KLATTARA_READ_PHONEMES` returns one.
///
/// # Safety
/// `engine` must be null or a live engine from [`klattara_create`], `input`
/// null or a NUL-terminated string, and `callback` must be safe to call
/// with `user`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn klattara_speak(
    engine: *mut KlattaraEngine,
    input: *const c_char,
    reading: c_int,
    callback: AudioCallback,
    user: *mut c_void,
) -> c_int {
    // SAFETY: the caller passes null or a live engine.
    let Some(engine) = (unsafe { engine.as_mut() }) else { return KLATTARA_INVALID };
    let Some(callback) = callback else { return KLATTARA_INVALID };
    if input.is_null() {
        return KLATTARA_INVALID;
    }
    let reading = match reading {
        KLATTARA_READ_TEXT => Reading::Text,
        KLATTARA_READ_SPELLED => Reading::Spelled,
        KLATTARA_READ_PHONEMES => Reading::Phonemes,
        _ => return KLATTARA_INVALID,
    };
    // SAFETY: the caller passes a NUL-terminated string.
    let input = unsafe { CStr::from_ptr(input) }.to_string_lossy();
    guard(KLATTARA_INTERNAL_ERROR, || {
        let mut samples: Vec<i16> = Vec::new();
        let mut on_audio = |chunk: &[f32]| {
            samples.clear();
            samples.extend(chunk.iter().map(|&x| (x.clamp(-1.0, 1.0) * 32767.0).round() as i16));
            // SAFETY: the caller guarantees the callback is safe with `user`.
            unsafe { callback(user, samples.as_ptr(), samples.len() as c_int) == 0 }
        };
        match speak_with(&input, reading, &mut engine.voice, engine.sample_rate, &mut on_audio) {
            Ok(true) => KLATTARA_OK,
            Ok(false) => KLATTARA_STOPPED,
            Err(_) => KLATTARA_INVALID,
        }
    })
}

/// Writes how UTF-8 `text` will be pronounced, in bracketed ARPAbet, into
/// `buffer` as a NUL-terminated string if it fits in `size` bytes. Returns
/// the size needed including the NUL, or KLATTARA_INVALID.
///
/// # Safety
/// `text` must be null or NUL-terminated, and `buffer` null or writable for
/// `size` bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn klattara_transcribe(text: *const c_char, buffer: *mut c_char, size: c_int) -> c_int {
    if text.is_null() {
        return KLATTARA_INVALID;
    }
    // SAFETY: the caller passes a NUL-terminated string.
    let text = unsafe { CStr::from_ptr(text) }.to_string_lossy();
    guard(KLATTARA_INTERNAL_ERROR, || {
        let result = transcribe(&text);
        let needed = result.len() + 1;
        if !buffer.is_null() && size >= 0 && needed <= size as usize {
            // SAFETY: the caller guarantees `size` writable bytes, and the
            // result plus its NUL fits.
            unsafe {
                std::ptr::copy_nonoverlapping(result.as_ptr(), buffer.cast::<u8>(), result.len());
                *buffer.add(result.len()) = 0;
            }
        }
        c_int::try_from(needed).unwrap_or(KLATTARA_INVALID)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    unsafe extern "C" fn collect(user: *mut c_void, samples: *const i16, count: c_int) -> c_int {
        let out = unsafe { &mut *user.cast::<Vec<i16>>() };
        out.extend_from_slice(unsafe { std::slice::from_raw_parts(samples, count as usize) });
        0
    }

    unsafe extern "C" fn stop_at_once(_: *mut c_void, _: *const i16, _: c_int) -> c_int {
        1
    }

    #[test]
    fn reports_its_version() {
        let version = unsafe { CStr::from_ptr(klattara_version()) };
        assert_eq!(version.to_str(), Ok(env!("CARGO_PKG_VERSION")));
    }

    #[test]
    fn speaks_through_the_c_interface() {
        let engine = klattara_create(22050);
        assert!(!engine.is_null());
        let mut audio: Vec<i16> = Vec::new();
        let user = (&mut audio as *mut Vec<i16>).cast::<c_void>();
        unsafe {
            assert_eq!(klattara_set_rate(engine, 2.0), KLATTARA_OK);
            assert_eq!(klattara_set_rate(engine, 100.0), KLATTARA_INVALID);
            assert_eq!(
                klattara_speak(engine, c"Hello, world.".as_ptr(), KLATTARA_READ_TEXT, Some(collect), user),
                KLATTARA_OK
            );
            assert!(audio.len() > 5000 && audio.iter().any(|&s| s.abs() > 3000));
            let result = klattara_speak(engine, c"Hello.".as_ptr(), KLATTARA_READ_TEXT, Some(stop_at_once), user);
            assert_eq!(result, KLATTARA_STOPPED);
            assert_eq!(
                klattara_speak(engine, c"[XX]".as_ptr(), KLATTARA_READ_PHONEMES, Some(collect), user),
                KLATTARA_INVALID
            );
            klattara_destroy(engine);
        }
    }

    #[test]
    fn abbreviations_can_be_read_as_written() {
        // "Inc." read in full ("incorporated") is longer than as written ("ink").
        let length = |expand: c_int| {
            let engine = klattara_create(22050);
            let mut audio: Vec<i16> = Vec::new();
            let user = (&mut audio as *mut Vec<i16>).cast::<c_void>();
            unsafe {
                assert_eq!(klattara_set_abbreviations(engine, expand), KLATTARA_OK);
                klattara_speak(engine, c"Apple Inc. is here.".as_ptr(), KLATTARA_READ_TEXT, Some(collect), user);
                klattara_destroy(engine);
            }
            audio.len()
        };
        assert!(length(1) > length(0) + 5000, "{} {}", length(1), length(0));
        assert_eq!(unsafe { klattara_set_abbreviations(std::ptr::null_mut(), 1) }, KLATTARA_INVALID);
    }

    #[test]
    fn phrase_prediction_can_be_turned_on() {
        // A break lengthens the syllable before it, so the sentence gets a
        // little longer.
        let length = |predict: c_int| {
            let engine = klattara_create(22050);
            let mut audio: Vec<i16> = Vec::new();
            let user = (&mut audio as *mut Vec<i16>).cast::<c_void>();
            let text = c"The old man walked slowly down the long dusty road toward the small town where he lived.";
            unsafe {
                assert_eq!(klattara_set_phrase_prediction(engine, predict), KLATTARA_OK);
                klattara_speak(engine, text.as_ptr(), KLATTARA_READ_TEXT, Some(collect), user);
                klattara_destroy(engine);
            }
            audio.len()
        };
        assert!(length(1) > length(0) + 500, "{} {}", length(1), length(0));
        assert_eq!(unsafe { klattara_set_phrase_prediction(std::ptr::null_mut(), 1) }, KLATTARA_INVALID);
    }

    /// The audio for a sentence, after `prepare` has set up the engine.
    fn spoken(prepare: impl FnOnce(*mut KlattaraEngine)) -> Vec<i16> {
        let engine = klattara_create(22050);
        let mut audio: Vec<i16> = Vec::new();
        let user = (&mut audio as *mut Vec<i16>).cast::<c_void>();
        prepare(engine);
        unsafe {
            klattara_speak(engine, c"Hello, world.".as_ptr(), KLATTARA_READ_TEXT, Some(collect), user);
            klattara_destroy(engine);
        }
        audio
    }

    /// Loud vowels used to drive the soft limiter to the rail at 8000 Hz:
    /// formants near Nyquist blew the cascade's peak gain up, and a steady
    /// /iy/ peaked at 3.4 before the limiter. With the resonator peak gain
    /// capped at its tuned-rate value, no sample reaches full scale.
    #[test]
    fn loud_vowels_do_not_reach_full_scale_at_8000_hz() {
        let engine = klattara_create(8000);
        assert!(!engine.is_null());
        let mut audio: Vec<i16> = Vec::new();
        let user = (&mut audio as *mut Vec<i16>).cast::<c_void>();
        unsafe {
            assert_eq!(
                klattara_speak(
                    engine,
                    c"Ah, oh, ee, oo, ah.".as_ptr(),
                    KLATTARA_READ_TEXT,
                    Some(collect),
                    user
                ),
                KLATTARA_OK
            );
            klattara_destroy(engine);
        }
        assert!(!audio.is_empty());
        let at_rail = audio.iter().filter(|&&s| s.abs() >= 32767).count();
        assert_eq!(at_rail, 0, "{} of {} samples at full scale", at_rail, audio.len());
    }

    #[test]
    fn lists_the_voices() {
        assert_eq!(klattara_voice_count(), 5);
        let name = |index| unsafe { CStr::from_ptr(klattara_voice_name(index)) }.to_str().unwrap();
        assert_eq!((name(0), name(1), name(2), name(3)), ("Steve", "Brittany", "Gary", "David"));
        let full = |index| unsafe { CStr::from_ptr(klattara_voice_full_name(index)) }.to_str().unwrap();
        assert_eq!(
            (full(0), full(1), full(2), full(3)),
            ("Standard Steve", "Breezy Brittany", "Giant Gary", "Delicate David")
        );
        assert_eq!((klattara_voice_pitch(3), klattara_voice_inflection(3)), (138.0, 0.8));
        assert_eq!(klattara_voice_gender(3), KLATTARA_MALE);
        assert_eq!((klattara_voice_pitch(0), klattara_voice_pitch(1), klattara_voice_pitch(2)), (110.0, 210.0, 78.0));
        assert_eq!(
            (klattara_voice_inflection(0), klattara_voice_inflection(1), klattara_voice_inflection(2)),
            (1.0, 1.0, 0.85)
        );
        assert_eq!(
            (klattara_voice_gender(0), klattara_voice_gender(1), klattara_voice_gender(2)),
            (KLATTARA_MALE, KLATTARA_FEMALE, KLATTARA_MALE)
        );
        assert_eq!((name(4), full(4)), ("Taylor", "Tiny Taylor"));
        assert_eq!((klattara_voice_pitch(4), klattara_voice_inflection(4)), (270.0, 1.15));
        assert_eq!(klattara_voice_gender(4), KLATTARA_FEMALE);
        for bad in [-1, 5] {
            assert!(klattara_voice_name(bad).is_null());
            assert!(klattara_voice_full_name(bad).is_null());
            assert_eq!(klattara_voice_pitch(bad), 0.0);
            assert_eq!(klattara_voice_inflection(bad), -1.0);
            assert_eq!(klattara_voice_gender(bad), KLATTARA_INVALID);
        }
    }

    #[test]
    fn the_voice_can_change_and_change_back() {
        let steve = spoken(|_| {});
        let brittany = spoken(|engine| unsafe {
            assert_eq!(klattara_set_voice(engine, 1), KLATTARA_OK);
        });
        assert_ne!(steve, brittany);
        // The speaking rate is the same, whoever speaks.
        assert_eq!(steve.len(), brittany.len());
        let back = spoken(|engine| unsafe {
            klattara_set_voice(engine, 1);
            klattara_set_voice(engine, 0);
        });
        assert_eq!(steve, back);
        let gary = spoken(|engine| unsafe {
            assert_eq!(klattara_set_voice(engine, 2), KLATTARA_OK);
        });
        assert_ne!(steve, gary);
        assert_eq!(steve.len(), gary.len());
        // Nothing of Gary's stays behind, his upper formants among it.
        let back = spoken(|engine| unsafe {
            klattara_set_voice(engine, 2);
            klattara_set_voice(engine, 0);
        });
        assert_eq!(steve, back);
        // Choosing a voice brings back its own pitch and inflection.
        let reset = spoken(|engine| unsafe {
            klattara_set_pitch(engine, 300.0);
            klattara_set_inflection(engine, 0.0);
            klattara_set_voice(engine, 0);
        });
        assert_eq!(steve, reset);
        unsafe {
            let engine = klattara_create(22050);
            assert_eq!(klattara_set_voice(engine, klattara_voice_count()), KLATTARA_INVALID);
            assert_eq!(klattara_set_voice(std::ptr::null_mut(), 0), KLATTARA_INVALID);
            klattara_destroy(engine);
        }
    }

    #[test]
    fn a_change_of_voice_keeps_the_rate() {
        let fast = spoken(|engine| unsafe {
            klattara_set_rate(engine, 2.0);
            klattara_set_voice(engine, 1);
        });
        let normal = spoken(|engine| unsafe {
            klattara_set_voice(engine, 1);
        });
        assert!(fast.len() < normal.len() * 3 / 4, "{} {}", fast.len(), normal.len());
    }

    #[test]
    fn the_gender_can_be_set_alone() {
        let steve = spoken(|_| {});
        let female = spoken(|engine| unsafe {
            assert_eq!(klattara_set_gender(engine, KLATTARA_FEMALE), KLATTARA_OK);
        });
        assert_ne!(steve, female);
        unsafe {
            let engine = klattara_create(22050);
            assert_eq!(klattara_set_gender(engine, 2), KLATTARA_INVALID);
            assert_eq!(klattara_set_gender(std::ptr::null_mut(), KLATTARA_MALE), KLATTARA_INVALID);
            klattara_destroy(engine);
        }
    }

    #[test]
    fn phoneme_input_lasts_on_the_engine_until_disabled() {
        let word = c"[HH AH0 L OW1].";
        let speak = |engine: *mut KlattaraEngine, input: &CStr, reading: c_int| {
            let mut audio: Vec<i16> = Vec::new();
            let user = (&mut audio as *mut Vec<i16>).cast::<c_void>();
            assert_eq!(unsafe { klattara_speak(engine, input.as_ptr(), reading, Some(collect), user) }, KLATTARA_OK);
            audio
        };
        let engine = klattara_create(22050);
        let as_text = speak(engine, word, KLATTARA_READ_TEXT);
        let as_word = speak(engine, word, KLATTARA_READ_PHONEMES);
        assert_ne!(as_text, as_word);
        assert!(speak(engine, c"[:phone klattara enable]", KLATTARA_READ_TEXT).is_empty());
        assert_eq!(speak(engine, word, KLATTARA_READ_TEXT), as_word);
        // It belongs to the engine: a change of voice leaves it on, another engine off.
        unsafe { klattara_set_voice(engine, 0) };
        assert_eq!(speak(engine, word, KLATTARA_READ_TEXT), as_word);
        let other = klattara_create(22050);
        assert_eq!(speak(other, word, KLATTARA_READ_TEXT), as_text);
        assert!(speak(engine, c"[:phone Klattara disable]", KLATTARA_READ_TEXT).is_empty());
        assert_eq!(speak(engine, word, KLATTARA_READ_TEXT), as_text);
        unsafe {
            klattara_destroy(engine);
            klattara_destroy(other);
        }
    }

    #[test]
    fn commands_change_the_voice_on_the_engine() {
        let speak = |engine: *mut KlattaraEngine, input: &CStr| {
            let mut audio: Vec<i16> = Vec::new();
            let user = (&mut audio as *mut Vec<i16>).cast::<c_void>();
            assert_eq!(
                unsafe { klattara_speak(engine, input.as_ptr(), KLATTARA_READ_TEXT, Some(collect), user) },
                KLATTARA_OK
            );
            audio
        };
        let text = c"Hello, world.";
        let brittany = spoken(|engine| unsafe {
            klattara_set_voice(engine, 1);
        });
        let high = spoken(|engine| unsafe {
            klattara_set_pitch(engine, 200.0);
        });
        let steve = spoken(|_| {});
        let engine = klattara_create(22050);
        assert!(speak(engine, c"[:vb]").is_empty());
        assert_eq!(speak(engine, text), brittany);
        assert!(speak(engine, c"[:voice Steve]").is_empty());
        assert_eq!(speak(engine, text), steve);
        assert!(speak(engine, c"[:cv pi 200]").is_empty());
        assert_eq!(speak(engine, text), high);
        // A change of voice replaces it, and a setter still works after it.
        assert!(speak(engine, c"[:vs]").is_empty());
        assert_eq!(speak(engine, text), steve);
        unsafe {
            klattara_set_pitch(engine, 200.0);
        }
        assert_eq!(speak(engine, text), high);
        // Speed, volume and reset work on the engine too.
        unsafe {
            klattara_set_pitch(engine, 110.0);
        }
        assert!(speak(engine, c"[:speed 500]").is_empty());
        assert!(speak(engine, text).len() < steve.len() * 3 / 4);
        assert!(speak(engine, c"[:reset]").is_empty());
        assert_eq!(speak(engine, text), steve);
        // Mistakes are spoken, and aren't errors to the program.
        let alert = speak(engine, c"Incorrect phoneme.");
        assert!(speak(engine, c"[:phone klattara enable]").is_empty());
        assert_eq!(speak(engine, c"[QQ]"), alert);
        assert!(speak(engine, c"[:phone klattara disable]").is_empty());
        assert!(!speak(engine, c"[:foo]").is_empty());
        assert_eq!(speak(engine, text), steve);
        // The other two readings don't take commands.
        let mut audio: Vec<i16> = Vec::new();
        let user = (&mut audio as *mut Vec<i16>).cast::<c_void>();
        unsafe {
            klattara_set_pitch(engine, 110.0);
            klattara_speak(engine, c"[:vb]".as_ptr(), KLATTARA_READ_SPELLED, Some(collect), user);
        }
        assert_eq!(speak(engine, text), steve);
        unsafe { klattara_destroy(engine) };
    }

    #[test]
    fn rejects_bad_arguments() {
        assert!(klattara_create(100).is_null());
        unsafe {
            let null = std::ptr::null_mut();
            assert_eq!(klattara_set_pitch(null, 110.0), KLATTARA_INVALID);
            assert_eq!(klattara_speak(null, c"x".as_ptr(), 0, Some(collect), null.cast()), KLATTARA_INVALID);
            klattara_destroy(null);
        }
    }

    #[test]
    fn pitch_goes_from_40_to_550_hz() {
        let engine = klattara_create(22050);
        unsafe {
            assert_eq!(klattara_set_pitch(engine, 40.0), KLATTARA_OK);
            assert_eq!(klattara_set_pitch(engine, 550.0), KLATTARA_OK);
            assert_eq!(klattara_set_pitch(engine, 39.0), KLATTARA_INVALID);
            assert_eq!(klattara_set_pitch(engine, 551.0), KLATTARA_INVALID);
            klattara_destroy(engine);
        }
    }

    #[test]
    fn transcribes_into_a_buffer() {
        let mut buffer = [0 as c_char; 64];
        let needed = unsafe { klattara_transcribe(c"hello".as_ptr(), buffer.as_mut_ptr(), 64) };
        let text = unsafe { CStr::from_ptr(buffer.as_ptr()) }.to_str().unwrap();
        assert_eq!(text, "[HH AH0 L OW1].");
        assert_eq!(needed as usize, text.len() + 1);
        assert_eq!(unsafe { klattara_transcribe(c"hello".as_ptr(), std::ptr::null_mut(), 0) }, needed);
    }
}
