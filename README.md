# Klattara

Klattara is a text-to-speech synthesizer for American English. It is built in the tradition of Dennis Klatt's formant synthesizers, the research behind DECtalk. It does not play back recordings of a human voice. Instead it computes every sound from a model of the vocal tract, so the voice stays clear and steady at very high speaking rates. That makes it a good fit for screen reader users who listen fast.

It ships as an add-on for the NVDA screen reader, as a Windows library (klattara.dll) with a plain C interface that other programs can use, and as KlattPad, a small program for typing text and hearing it spoken, which also runs in a web browser. It is also a system voice for VoiceOver on macOS 13 and later and on iPhone and iPad with iOS 16 and later, a text-to-speech engine for TalkBack and other apps on Android 2.2 and later, and a command and Speech Dispatcher module for Orca on Linux and FreeBSD. Each of these has a README in its folder under src/plat.

## Features

- A cascade and parallel formant synthesizer after Klatt (1980), with the voicing source, spectral tilt and pitch flutter of Klatt and Klatt (1990), and creaky voice.
- Intelligibility at fast rates comes first. Speech is compressed evenly, so every timing relation within and between sounds is kept, and pauses shrink faster than speech does.
- Pronunciation from the CMU Pronouncing Dictionary, about 135,000 words, with a hand-written list of common modern words and names that it lacks or gets wrong ("YouTube", "email", "Nietzsche"). Words in neither go to a letter-to-sound model trained on the same dictionary, helped by common endings and by compounds of known words.
- Klatt's (1979) duration rules, SharpVox's Fujisaki pitch model for each phrase, and smooth formant movement between sounds. That includes flapped T and D ("butter"), syllabic L and N ("bottle", "button"), a glottal catch on T at the end of a syllable ("bat now", "button"), a soft R after vowels, vowels pulled back before a dark L ("fill", "bell", "fool"), and front K and G before front vowels ("key", "geese").
- Text normalization for everyday reading:
  - Numbers, including ordinals, decimals, fractions and phone numbers.
  - Money in dollars, pounds, euros and yen, with scales ("$5M", "$10bn") and other countries' dollars ("US$", "A$").
  - Times, including with a dot before am or pm ("1.40 pm"), dates and years. Numeric dates are read month first ("10/04/2014" is October fourth), unless only day first can be right ("25/08/2014"). Dates with dots are read day first ("10.04.2014" is April tenth).
  - Units of measure, including squares, cubes and rates ("km²", "m³/s", "km/h"), and feet and inches marks ("6' 1"").
  - Roman numerals: a king's or pope's number after the name ("Henry VIII" is "Henry the eighth"), and a plain number elsewhere ("World War II", "Final Fantasy VII").
  - Abbreviations, including US states in addresses, and two capital letters spelled in ordinary text ("the US", "photo ID").
  - Greek letters, web and email addresses ("Games.com", "name@example.com"), and British spellings.
- Homographs are chosen by context: "lead" the metal or the verb, "read" in the present or the past, "Polish" or "polish".
- Optional phrase prediction, as in Eloquence: long sentences without commas are broken into phrases, each with its own pitch contour.
- Five voices: Steve, the default, Brittany, Gary, a deep, giant voice, David, a frail, breathy older man, and Taylor, a child. NVDA and KlattPad show their full names, Standard Steve, Breezy Brittany, Giant Gary, Delicate David and Tiny Taylor, and commands and programs use the short ones. Each voice has a gender, which chooses its model of the vocal tract. Brittany's vowels come from measurements of women's speech, not from raising Steve's pitch (Hillenbrand and others 1995). The voices are defined in src/engine/src/voicedefs.rs.
- Phoneme input, as in DECtalk: a command in the text lets you write a word's sounds in ARPAbet in among ordinary words.
- Singing, as in DECtalk: any sound can have a written length and pitch, with notes from C2 to C5 sung with vibrato, or a pitch in Hz with none.
- Commands in the text, as in DECtalk, to change voice, to customize a voice's pitch, inflection, head size, roughness and breathiness, and to set the speed, volume and vibrato.
- Live control of rate, pitch, inflection (how much the pitch moves) and volume.
- No GPL code, no SAPI and none of DECtalk's code. Everything is written from published papers and openly licensed data.

## Installing the NVDA add-on

The add-on needs NVDA 2019.3 or later, and runs on any Windows that NVDA runs on, back to Windows 7 with NVDA 2023.3 and earlier. It works in both 32-bit NVDA, as NVDA was before 2026, and 64-bit NVDA.

1. Download klattara-1.9.6.nvda-addon.
2. Open the file while NVDA is running, and confirm that you want to install it.
3. Restart NVDA when it asks.
4. Press NVDA+Control+S to open the synthesizer list, choose Klattara, and press Enter.

### Recommended settings

You find these in NVDA's Voice settings, opened with NVDA+Control+V.

1. Voice: Standard Steve, the default, Breezy Brittany, Giant Gary, Delicate David or Tiny Taylor. Each voice's pitch, inflection and voice quality are stored with it, so choosing a voice sets those sliders to that voice's values. A change you make to them lasts until you choose another voice. Saved values have the last word on loading, as with pitch.
2. Rate: 15 is the normal rate, about 190 words per minute. 41 or 42 is about 460 to 470 words per minute, the fastest rate where Klattara has tested clearest so far. The slider goes up to about 1090 words per minute, so there is no separate rate boost. For an exact rate, open NVDA Settings, then the Klattara category, check "Use speech rate in words per minute", and set "Speech rate in words per minute": 190 is the normal rate, 30 the slowest and 1920 the fastest the engine takes. The rate is the engine's measured table, not words per minute divided by 190, so 380 is 1.87 times normal and 1600 is 7.17 times normal. Moving the rate slider switches the exact rate off again.
3. Pitch: 14 is Steve's own pitch, 110 Hz, 33 is Brittany's, 210 Hz, 7 is Gary's, 78 Hz, 19 is David's, 138 Hz, and 45 is Taylor's, 270 Hz. For an exact pitch, open NVDA Settings, then the Klattara category, check "Use base pitch in hertz", and set "Base pitch in hertz": the engine takes 40 to 550 Hz. Moving the pitch slider switches the exact pitch off again. The hertz value follows the voice while the exact pitch is off, so turning it on starts at the voice's own pitch.
4. Inflection: 40, normal pitch movement, is Steve's and Brittany's, 34 is Gary's, 32 is David's and 46 is Taylor's. Set it to 0 for a monotone.
5. Expand abbreviations: checked by default. When checked, "Dr." is read "doctor" and "Calif." is read "California". When unchecked, abbreviations are read as written: spelled out when they have no vowel, and sounded out when they do.
6. Phrase prediction: unchecked by default, as most screen reader users prefer. When checked, a long sentence without commas is broken into phrases where a reader would break it, such as before "which" or "toward": the pitch falls a little and starts afresh, with no pause. It can make long sentences in documents easier to follow.
7. Flutter: off by default. How much the pitch wavers, slowly and unevenly, as a shaky voice does. David has the most of it, at 60, where the other voices have 25.
8. Head size: the size of the head, as a percentage: a larger head lowers the formants, as a longer vocal tract does. Gary is at 120, David at 94 and Taylor at 89.
9. Roughness: how uneven the voice is from one pulse to the next. Gary is at 8 and David at 16.
10. Breathiness: the level of breath noise through the voice, in dB. Brittany is at 36, David at 52 and Taylor at 24.
11. Open quotient: how long the vocal folds stay open in each cycle, as a percentage: a longer open phase sounds fuller and less buzzy. Steve is at 55, Brittany at 65, Gary at 60, David at 70 and Taylor at 58.
12. Smoothness: how soft the voice is: more takes the edge off it, but not off consonants. Brittany is at 12, Gary at 8, David at 28 and Taylor at 4.
13. Female vocal tract: when checked, the voice uses the female model of the vocal tract, with its higher formants, whatever voice is chosen. Brittany and Taylor use it.
14. Baseline fall, hat rise, stress rise and quickness: how the voice moves its pitch through a phrase, DECtalk's bf, hr, sr and qu. Steve is at 18, 18, 32 and 40; Brittany at 12, 16, 36 and 58; Gary at 10, 22, 26 and 14; David at 8, 14, 20 and 6; Taylor at 5, 20, 42 and 72.
15. Lax breathiness: breath that comes up and softens the voice only at the ends of sentences and just before voiceless sounds, DECtalk's lx. Brittany is at 65, Gary at 8, David at 70 and Taylor at 30.
16. Richness: the open quotient from the other end, so moving one moves the other. More is thinner and buzzier, and less is fuller. Steve is at 50, Brittany at 36, Gary at 43, David at 29 and Taylor at 46.
17. Voicing level, frication level, aspiration level and nasal level: how loud each kind of sound is, as a percentage of normal, from 0 to 200. Every voice is at 100. Voice commands, below, says which sounds each one covers, under `vvl`, `fvl`, `avl` and `nvl`.
18. F4, F5 and F6 in hertz, and their bandwidths: the upper formants, which stay put from sound to sound and give a voice much of its character. 0 is automatic: the engine's own value, which follows head size and the vocal tract. Gary and David start with their own F4 and F5 and those two bandwidths, and Gary with his own F6 as well. Everything else starts at 0.
19. Sample rate: the rate the synthesizer runs at, chosen from twenty rates in Hz, from 8000 to 96000. 22050 is the default. Higher rates carry more of the hiss of S and F, lower ones sound duller. At 8000 Hz the engine widens the highest formants so loud vowels stay off the rail, and the fricatives are brought down into the band, so S keeps its hiss. The hiss and breathiness are kept at the same level at every rate, so full breathiness doesn't clip at 8000, and the noise scaling never boosts above 22050, so it doesn't clip at 96000 either. All twenty rates from 8000 to 96000 are covered.

## KlattPad

KlattPad is a window for typing text and hearing Klattara speak it. It is a plain Windows program, klattpad.exe, that needs nothing else installed, and it is built from standard Windows controls so that screen readers can read all of it.

KlattPad also runs in any web browser, on a Mac, Linux, a Chromebook or a phone: see src/plat/web. It has every setting the NVDA add-on has, such as the rate in words per minute, the base pitch in hertz, each voice's own `[:cv]` settings and all twenty sampling rates, where the Windows program has the voice, rate and volume.

The window has a multi-line edit field on the left. On the right, from top to bottom, are the Voice box and the Rate and Volume sliders, and along the bottom are the Play, Pause and Stop buttons. The Rate slider works as the NVDA add-on's does, with 15 as normal, and the Volume slider starts at full.

- F5 plays. With text selected, it plays the selection, and otherwise all the text. A change to the voice, rate or volume applies the next time you press Play. If speech is paused, F5 resumes it.
- F6 pauses, and the Pause button and menu item change to Resume until you press it again.
- F7 stops.

Tab and Shift+Tab move between the controls, and coming back to the edit field leaves the cursor where it was. Ctrl+Tab types a tab in the edit field.

The menus are:

1. File: New (Ctrl+N), Open (Ctrl+O), Save (Ctrl+S), Save As (Ctrl+Shift+S), Export WAV (Ctrl+E) and Exit. Files open in UTF-8, UTF-16 or Windows-1252, and save as UTF-8. Export WAV speaks all the text to a file, using the current voice, rate and volume.
2. Edit: Undo, Cut, Copy, Paste, Delete and Select All, with their usual keys.
3. Speech: Play, Pause and Stop, then a Voice submenu.

Text goes straight to the engine, so phoneme input, voice commands and singing work here: see those sections below. Each Play starts from the controls, with phoneme input off, so a document sets what it needs with its own commands. A selection follows the commands before it, so one line of a song plays as it does in the song.

## Using the library from other programs

klattara.dll is a Windows library, in 64-bit and 32-bit versions. The 64-bit version needs Windows 10 or later, and the 32-bit version, as the NVDA add-on carries it, Windows 7 or later. It needs nothing else installed: Microsoft's C runtime is built in. Its interface is declared in src/plat/windows/klattara.h. Every function catches internal errors and returns an error code instead of crashing the program that calls it. An engine may be used from any thread, but from only one thread at a time. Text can be any length: very long text is read in pieces, so memory stays small and speech starts at once.

On 32-bit Windows, the functions and the audio callback use the C calling convention (cdecl). The header says so for C and C++ programs; programs in other languages need to declare it themselves.

### The C interface

- `klattara_version()` returns the library version, such as "1.9.7".
- `klattara_create(sample_rate)` makes an engine at 8000 to 96000 Hz; 22050 is recommended. It returns NULL if the rate is out of range.
- `klattara_destroy(engine)` frees an engine.
- `klattara_voice_count()` returns how many voices there are. They are numbered from 0, and the first is the default.
- `klattara_voice_name(index)` returns a voice's name as a constant string, or NULL if there is no such voice.
- `klattara_voice_full_name(index)` returns the name to show people, such as "Giant Gary", in the same way. Commands use the short name.
- `klattara_voice_pitch(index)` returns a voice's base pitch in Hz, or 0 if there is no such voice.
- `klattara_voice_inflection(index)` returns a voice's inflection, or -1 if there is no such voice.
- `klattara_voice_gender(index)` returns a voice's gender, `KLATTARA_MALE` or `KLATTARA_FEMALE`, or `KLATTARA_INVALID` if there is no such voice.
- `klattara_set_voice(engine, index)` changes to a voice: its gender, pitch, inflection and voice quality. Rate, volume and how text is read stay as they are.
- `klattara_set_gender(engine, gender)` sets which model of the vocal tract the current voice uses, for making a voice of your own. Nothing else changes, so set the pitch as well.
- `klattara_set_rate(engine, rate)` sets the speaking rate. 1.0 is normal and 2.0 twice as fast. The range is 0.2032 to 8.5276, which is 30 to 1920 words per minute.
- `klattara_set_pitch(engine, hz)` sets the base pitch, 40 to 550 Hz. Each voice has its own default, 110 for Steve, 210 for Brittany, 78 for Gary, 138 for David and 270 for Taylor.
- `klattara_set_inflection(engine, inflection)` sets the pitch movement, from 0 for a monotone through 1 for normal, up to 2.5. Each voice has its own default, 1 for both Steve and Brittany, 0.85 for Gary, 0.8 for David and 1.15 for Taylor.
- `klattara_set_volume(engine, volume)` sets the volume, from 0 for silence through 1 for normal, up to 2.
- `klattara_set_abbreviations(engine, expand)` reads abbreviations in full when expand is nonzero, which is the default, or as written when it is zero.
- `klattara_set_phrase_prediction(engine, predict)` breaks long stretches of text without punctuation into phrases when predict is nonzero. It is off by default.
- `klattara_speak(engine, input, reading, callback, user)` speaks UTF-8 input. It hands signed 16-bit mono samples to the callback in chunks as they are made. The callback returns 0 to go on, or nonzero to stop at once. The reading is one of three constants:
  - `KLATTARA_READ_TEXT` for ordinary text.
  - `KLATTARA_READ_SPELLED` to read character by character.
  - `KLATTARA_READ_PHONEMES` for bracketed ARPAbet, such as "[HH AH0 L OW1]".
- `klattara_transcribe(text, buffer, size)` writes how text will be pronounced, in bracketed ARPAbet. It returns the buffer size needed, including the terminating NUL.

The functions return `KLATTARA_OK` (0) on success, and `KLATTARA_STOPPED` (1) when the callback stopped speech early. They return `KLATTARA_INVALID` (-1) for a null pointer, a value out of range or bad phonetic input, and `KLATTARA_INTERNAL_ERROR` (-2) if something went wrong inside.

A short example:

```c
static int on_audio(void *user, const int16_t *samples, int count) {
    /* Send count samples to the sound card or a file. */
    return 0;
}

KlattaraEngine *engine = klattara_create(22050);
klattara_set_rate(engine, 2.0);
klattara_speak(engine, "Hello, world.", KLATTARA_READ_TEXT, on_audio, NULL);
klattara_destroy(engine);
```

### Phoneme input

Ordinary text can contain a command that turns on phoneme input, written as in DECtalk. Upper or lower case and extra spaces don't matter.

- `[:phone klattara enable]` turns phoneme input on.
- `[:phone klattara disable]` turns it off, which is how an engine starts.

The setting stays on the engine until it is changed, across calls and changes of voice. While it is on, a bracket of ARPAbet is spoken as one word, in among ordinary text:

    [:phone klattara enable] Say [HH AH0 L OW1] now. [:phone klattara disable]

The stress digits are 0 for unstressed, 1 for primary and 2 for secondary. Besides the sounds of the CMU Pronouncing Dictionary, you can use AX for a schwa, DX for a flap and LX for a dark L. With phoneme input off, a bracket with no colon is ordinary text, such as a citation like "[1]". With it on, any bracket is taken as sounds, so that one says "Incorrect phoneme": see Mistakes below.

Commands are only read from ordinary text, not from `KLATTARA_READ_SPELLED` or `KLATTARA_READ_PHONEMES`. A program that reads text it doesn't control should remove `[:` from it first, as the NVDA add-on does. In NVDA, "[:phone klattara enable]" on a web page is read as the words "phone klattara enable", and phoneme input stays off.

### Voice commands

Ordinary text can also contain commands that change the voice from that point on. Upper or lower case and extra spaces don't matter. What a command sets stays on the engine until something changes it, across calls.

To change voice, use the voice's first letter or its name:

- `[:vs]` or `[:voice Steve]`
- `[:vb]` or `[:voice Brittany]`
- `[:vg]` or `[:voice Gary]`
- `[:vd]` or `[:voice David]`
- `[:vt]` or `[:voice Taylor]`

To customize the voice, use `[:cv]` with any of these settings, in any order, such as `[:cv pi 150 hs 110 br 40]`:

1. `pi`, average pitch: 40 to 550 Hz.
2. `in`, inflection: 0 to 250 percent of normal pitch movement, where 0 is a monotone and 100 is normal.
3. `hs`, head size: 64 to 135 percent of normal, starting at 100, or 120 for Gary, 94 for David and 89 for Taylor. A larger head sounds lower and deeper, because its longer vocal tract lowers every resonance by the same share.
4. `rg`, roughness: 0 to 100, starting at 0, or 8 for Gary and 16 for David. It makes the voice uneven from one pulse to the next.
5. `br`, breathiness: 0 to 72 dB, the level of breath noise through the voice. Steve and Gary start at 0, Brittany at 36, David at 52 and Taylor at 24.
6. `rc`, richness: 0 to 100 percent. More weakens the lowest harmonics, which sounds thinner and buzzier, and less strengthens them, which sounds fuller and softer. Steve is at 50, Brittany at about 36, Gary at about 43, David at about 29 and Taylor at about 46.
7. `sm`, smoothness: 0 to 100 percent. More takes the edge off the voice by weakening its high frequencies. Only the voice softens, so at high settings consonants like S stand out more. Steve is at 0, Brittany at 12, Gary at 8, David at 28 and Taylor at 4.
8. `ge`, gender: 0 or f for female, and 1 or m for male. It chooses the model of the vocal tract and changes nothing else, so set the pitch as well.
9. `f4`, `f5` and `f6`, the upper formants: F4 from 2000 to 6000 Hz, F5 from 2500 to 6000 Hz and F6 from 3000 to 9000 Hz. Steve has 3300, 3750 and 4900, Brittany about 3861, 4388 and 5733, Gary 3400, 3650 and 5600 before his head size lowers them, David 3450, 4100 and 4900 before his raises them, and Taylor the same as Brittany before theirs does.
10. `b4`, `b5` and `b6`, their bandwidths: 100 to 4000 Hz each, where wider is duller and narrower rings more. Steve has 250, 200 and 1000, Brittany about 313, 250 and 1250, Gary 300, 300 and 1000, David 340, 380 and 1000, and Taylor the same as Brittany before head size.
11. `fl`, flutter: 0 to 100 percent. More makes the pitch waver, slowly and unevenly, as a shaky voice does, and 0 holds it steady. David is at 60 and the other voices at 25. It follows inflection up to normal, so a monotone has none.
12. `vvl`, `fvl`, `avl` and `nvl`, how loud each kind of sound is: 0 to 200 percent of normal, where 100 is normal, 50 is about 6 dB quieter, 200 about 6 dB louder and 0 is off. Every voice starts at 100.
    - `vvl`, voicing: vowels and everything else the vocal folds sound, including M, N and NG. With it at 0, a voice's breath is left, so `[:cv vvl 0 br 60]` whispers.
    - `fvl`, frication: the hiss of S, SH and F, and the bursts of stops like T and K.
    - `avl`, aspiration: H, and the puff of air after P, T and K. The breath of a breathy voice is `br` instead.
    - `nvl`, nasals: M, N and NG only, and vowels stay as they are. This one comes on top of `vvl`.
13. `fa`, baseline fall, DECtalk's `bf`: 0 to 90. How far the pitch's baseline falls through each phrase, and 0 is flat. Steve is at 18, Brittany 12, Gary 10, David 8 and Taylor 5.
14. `ha`, hat rise, DECtalk's `hr`: 0 to 100. How high the slow rise over each phrase goes, and 0 is none. Steve is at 18, Brittany 16, Gary 22, David 14 and Taylor 20.
15. `st`, stress rise, DECtalk's `sr`: 0 to 100. How large the accent on each stressed word is, and 0 is none, which sounds close to a monotone. Steve is at 32, Brittany 36, Gary 26, David 20 and Taylor 42.
16. `qk`, quickness, DECtalk's `qu`: 0 to 100 percent. How quickly the pitch responds, as a larger larynx is slower. Steve is at 40, Brittany 58, Gary 14, David 6 and Taylor 72.
17. `lx`, lax breathiness, DECtalk's `lx`: 0 to 100 percent. Breath that comes up and softens the voice only at the ends of sentences and just before voiceless sounds, where `br` runs all the way through. Steve is at 0, Brittany 65, Gary 8, David 70 and Taylor 30.
18. `oq`, open quotient: 20 to 90 percent. How long the vocal folds stay open in each cycle, where more is softer and fuller and less is thinner and buzzier. It sets the same thing as `rc` from the other end, so `oq 55` is `rc 50`, and whichever comes last counts. Steve is at 55, Brittany 65, Gary 60, David 70 and Taylor 58.

The numbers for `fa`, `ha` and `st` are on DECtalk's scale, where Steve has the values of its Perfect Paul. They aren't literal Hz, because pitch moves in proportion to each voice: `fa 18` is about 2 semitones on any voice, which is about 13 Hz on Steve.

F1 to F3 change with every sound, so they have no settings. F4 to F6 stay put, which gives a voice much of its character. A value you set is that many Hz on either gender's model, and head size still moves it: `[:cv f4 4000 hs 125]` puts F4 at 3200. F6 is the value on most sounds, and the sharp sounds that raise it, such as S, rise by the same share, so `f6` also changes how sharp S sounds. Formants set close together add up and get louder: F4 and F5 both at 2600 Hz are nearly 6 dB louder and start to distort, and `volume` brings that back down.

Three more commands don't depend on the voice, so a change of voice leaves them as they are, along with phoneme input and the vibrato settings below:

- `[:speed 400]` or `[:spd 400]` sets the speed, in words per minute, from 30 to 1920. That is the pace on ordinary text: short sentences run slower than the number, and long ones with few pauses faster.
- `[:volume 50]` sets the volume as a percentage, from 0 to 200, where 100 is normal.
- `[:reset]` returns every setting to how an engine starts, including the voice, speed, volume, vibrato, phoneme input, and the settings for abbreviations and phrase prediction.

A value beyond a setting's limits stops at the limit. Changing voice replaces all the `[:cv]` settings with that voice's own values.

A voice command breaks the speech where it falls, because the speech before it is spoken as the voice was. In NVDA these commands are read as words and do nothing, as with phoneme input.

### Mistakes

As in DECtalk, a mistake is spoken aloud in the current voice, as a sentence of its own, and the text goes on. There are four alerts:

- "Incorrect phoneme": with phoneme input on, a bracket holding something that isn't a sound, or a bad length or pitch. That includes a citation like "[1]". An empty bracket is no mistake.
- "Incorrect command": a command that doesn't exist, such as `[:foo]`, or a slice in program text like `a[:5]`.
- "Incorrect parameter": something a command can't use, such as `[:speed fast]`, `[:cv xx 5]` or `[:reset now]`.
- "Incorrect value": a value that is missing or isn't one of the choices, such as `[:speed]`, `[:voice nobody]` or `[:cv ge 2]`.

What comes before a mistake in its bracket still counts, and the rest of the bracket is skipped. `[HH AH0 QQ L OW1]` speaks the first two sounds and then the alert, and `[:cv pi 150 xx 5 br 40]` sets the pitch, says the alert, and leaves the breathiness alone.

If a bracket is never closed, you hear the alert and the words after it are read as ordinary text. DECtalk skips everything up to the next closing bracket instead, which can lose a long stretch of a document.

A number beyond a setting's limits is not a mistake: it stops at the limit. With `KLATTARA_READ_PHONEMES`, a bad phoneme returns an error to the program and says nothing, because there the whole input is meant to be phonetic. In NVDA none of these alerts can happen, because the add-on removes `[:` from what it reads and leaves phoneme input off.

### Singing

Phonetic input can be sung, in the same ARPAbet. After any sound, `<milliseconds,pitch>` gives it a length and a pitch, with no space before it:

    [:phone klattara enable] [D EY1<900,27> Z IY0<900,24>] [D UW1<1800,15>].

- A pitch of 1 to 39 is a note, sung with vibrato of the same strength on every note. 1 is C2, 13 is C3, 25 is C4, 34 is the A above middle C at 440 Hz, and 37 is C5. They climb by semitones, and 38 and 39 are also C5.
- A pitch of 40 to 550 is in Hz, with no vibrato.
- `<milliseconds>` gives only a length, and `<,pitch>` gives only a pitch.
- `_<milliseconds>` is a rest.

Three commands change the vibrato on notes:

- `[:vibspeed 6.2]` sets how fast it swings, from 0 to 20 Hz. It starts at 6.2.
- `[:vibdepth 25]` sets how far it swings the pitch either way, from 0 to 200 cents, the same interval on every note. A hundred cents is a semitone. It starts at 25.
- `[:vibdelay 200]` sets how long each note holds still before its vibrato starts, from 0 to 5000 ms. It starts at 0, where the vibrato carries on from one note to the next.

The vibrato is a smooth sine wave, and it fades in over about a tenth of a second.

A stretch of speech with a written pitch follows only its written pitches: it has no accents and no falling end. A sound with no pitch of its own holds the pitch before it. A new note takes 100 ms to arrive, and a new pitch in Hz glides across the whole of its sound. The voice's pitch, inflection and speaking rate don't change a song: every voice sings the same notes, and a written length stays exact at any rate. Sounds with no written length still follow the rate.

Songs are written as phonetic input, so they need phoneme input turned on, or `KLATTARA_READ_PHONEMES`. A bad length or pitch says "Incorrect phoneme", or with `KLATTARA_READ_PHONEMES` is an error. The NVDA add-on doesn't sing, because it removes commands from what it reads, but KlattPad does.

### The Rust interface

The engine is the Rust crate in src/engine. A `Voice` holds the settings: gender, pitch, inflection, rate, volume, whether to expand abbreviations, whether to use phrase prediction, and the voice quality. `Voice::default()` is Steve, and `find_voice` gets another voice by name from `VOICES`. `speak_text` returns a whole utterance as samples between -1 and 1. `speak_with` streams audio to a closure as it is made, and keeps any change a command makes to the `Voice` it is given. `transcribe_with` gives the pronunciation in bracketed ARPAbet. `wav::write_wav` saves samples to a WAV file.

```rust
use klattara::{Voice, speak_text, wav};

let voice = Voice { rate: 2.0, ..Voice::default() };
let audio = speak_text("Hello, world.", &voice, 22050);
wav::write_wav("hello.wav", &audio, 22050)?;
```

Another voice comes from its definition:

```rust
use klattara::{Voice, find_voice};

let brittany = Voice::from(find_voice("Brittany").unwrap());
```

## Building from source

You need Rust 1.99 or later; the code uses the 2024 edition. To build the engine and klattara.dll, run this from the project folder:

    cargo build --release

The DLL is written to target/release/klattara.dll. It needs Windows 10 or later, as everything built with Rust's ordinary Windows targets does.

The 32-bit version is built for Windows 7 and later, since 32-bit NVDA ran on Windows 7 until 2023.3. Rust's Windows 7 target has no ready-built standard library, so the nightly compiler builds one from its source. Install it once, then build:

    rustup toolchain install nightly --component rust-src
    cargo +nightly build --release -p klattara-windows --target i686-win7-windows-msvc -Z build-std

That DLL is written to target/i686-win7-windows-msvc/release/klattara.dll. The ordinary 32-bit target, i686-pc-windows-msvc, builds with the stable compiler, but its DLL needs Windows 10.

To build the NVDA add-on, you also need the nightly compiler above, and Python with the py launcher: 64-bit Python, and 32-bit Python 3.7 and 3.11. The add-on runs on NVDA 2019.3 and later, and the build tests the driver on NVDA's own source code for each kind of NVDA it supports, each on the Python that NVDA runs on. So clone NVDA into the project folder first, its master branch and four releases:

    git clone --depth 1 https://github.com/nvaccess/nvda nvda-master
    git clone --depth 1 --branch release-2025.1 https://github.com/nvaccess/nvda nvda-release-2025.1
    git clone --depth 1 --branch release-2024.4 https://github.com/nvaccess/nvda nvda-release-2024.4
    git clone --depth 1 --branch release-2023.3 https://github.com/nvaccess/nvda nvda-release-2023.3
    git clone --depth 1 --branch release-2019.3 https://github.com/nvaccess/nvda nvda-release-2019.3
    python src/plat/nvda/build.py

That builds both DLLs, tests the 64-bit one on NVDA's master branch with 64-bit Python and the 32-bit one on each release, 2019.3 and 2023.3 with Python 3.7 and 2024.4 and 2025.1 with Python 3.11, and writes dist/klattara-1.9.6.nvda-addon, which carries both. The version in its name comes from src/plat/nvda/addon/manifest.ini. If a clone or a Python is missing, the build says what to get before it builds anything. KlattPad needs nothing more than `cargo build --release`, which writes target/release/klattpad.exe.

To correct a word's pronunciation, or add a word, edit src/data/extra_words.dict and rebuild. The notes at the top of that file explain the format.

To add or change a voice, edit the list in src/engine/src/voicedefs.rs and rebuild. The library and the NVDA add-on offer whatever voices are in that list.

To try the voice without NVDA, the say example writes a WAV file and prints the pronunciation it used. Add `--voice=Brittany` before the text for another voice:

    cargo run --release --example say -- "Hello, world." samples/hello.wav 2.0

## Testing

Run the unit tests with `cargo test --release`. They check the signal processing, durations, text reading and the C interface. Add `--target i686-pc-windows-msvc` to run them in 32-bit, or run them as the add-on's 32-bit DLL is built, for Windows 7, with `cargo +nightly test --release --target i686-win7-windows-msvc -Z build-std`.

src/plat/klattpad/test_klattpad.py tests KlattPad itself: the real program, through its real window, on a hidden desktop so that it doesn't take the focus. Playing is tested at volume 0, so it makes no sound. Its first lines say how to run it.

src/plat/nvda/test_cv_mechanism.py checks that the voice settings the NVDA add-on sends make each voice sound exactly as it does on its own. It reads them from the driver and runs on the library that `cargo build --release` writes, so it needs neither NVDA nor its source.

The tools in src/tools measure how clear the voice is, using a speech recognizer as a stand-in for a listener. They need a Python environment in .venv with faster-whisper and numpy installed. They test the default voice, or the one named by the KLATTARA_VOICE environment variable. The scores show whether sounds stay distinct, but not whether a voice sounds good: a recognizer always prefers a brighter voice to a breathier one, so voice quality is judged by ear.

- intelligibility.py reads the Harvard sentences in sentences.tsv at chosen rates, and reports the share of words the recognizer got right.
- word_pairs.py checks whether pairs of words that differ in one sound, such as "bat" and "pat", stay distinct at a given rate. It uses three lists: word_pairs.tsv, vowel_pairs.tsv and final_pairs.tsv.
- homograph_eval.py scores the homograph choices against the Wikipedia Homograph Data. The data is not included; the tool's own description says how to get it.
- normalization_eval.py compares how numbers, dates and abbreviations are read against the Sproat and Jaitly (2016) text normalization data. That data is large and is not included. Look for errors in its training files, and keep the standard test set, from the last file, for the final score.
- train_lts.py retrains the letter-to-sound model from CMUdict, and build_homographs.py rebuilds the homograph table.

## How it works

1. Text is split into sentences and phrases. Numbers, dates, money, abbreviations and symbols are turned into words. With phrase prediction on, a long stretch without punctuation is also split, before words that start a new group, such as "and it", "which" or a preposition, into parts of similar length (Bachenko and Fitzpatrick 1990).
2. Each word's pronunciation comes from the dictionary or a homograph rule. A word the dictionary lacks is built from its stem if it has a common ending ("rebooted"), or else goes to the letter-to-sound model, whose main stress is checked against a table of word endings ("relegation"). If the model is unsure of a word, and it is made of two known words ("webcam"), it is said as those two words. Endings like -s and -ed are marked, since they change how the word is timed. Each word keeps a single main stress. A compound stresses its first part ("MIcrosoft"), and words like "nineteen" and "outside" follow the rhythm of the sentence ("she's nineTEEN", "NINEteen EIGHty").
3. The sounds are grouped into syllables, and each takes the right variant for its position, such as an aspirated, a flapped or a glottalized T. Before a glottalized T, the voice turns creaky, lower and uneven, as most American speakers' voices do (Garellek and Seyfarth 2016).
4. Klatt's duration rules set each sound's length from its stress, its place in the word and phrase, and its neighbors. Punctuation sets the pauses: a comma or parenthesis is the shortest, a semicolon, colon or dash is twice that, and the end of a sentence three times. The whole timeline is then compressed to the speaking rate, and the pauses shrink together, so they stay apart at any speed.
5. A pitch contour is laid over each phrase, using the intonation model of SharpVox. Two filters make the shape, in the manner of Fujisaki and Hirose (1984): a slow rise and fall over the phrase, and a quicker step up and down for each accented word. The last stressed word carries the main accent, and earlier ones a smaller one, smaller again for one-syllable words and for light words like "get" or "very". The baseline declines through each phrase, and phrases after a comma sit lower. A statement falls from its main accent to its end, while a comma and a yes-no question rise on their last vowel. Each sound also nudges the pitch a little: high vowels and voiceless consonants lift it, and nasals and voiced consonants lower it. The voice's pitch is the average of each phrase. At fast rates, the rises and falls speed up with the speech. Following Bell Labs' accent rules (Hirschberg 1993), words that only link clauses, such as "which" in mid-sentence or "because", get no accent, and neither does a word mentioned before ("buy a DOG, but I'm allergic to dogs"), unless it is a name or a number. Questions that start with a question word, such as "What time is it?", fall like statements, as most do in American speech; other questions rise.
6. Each sound has targets for the formants, the resonances of the vocal tract. Smooth transitions join the targets, so the resonances glide from one sound to the next. A female voice takes each target from a table of its own, because a shorter vocal tract is not simply the same one scaled: women's first formant is 7 to 29 percent higher than men's, depending on the vowel.
7. The formant synthesizer turns these tracks into audio: a glottal pulse and noise sources shaped by a chain of resonators.

## Project layout

- src/engine: the speech engine, as a Rust library, with examples.
- src/plat/windows: klattara.dll and its C header.
- src/plat/klattpad: KlattPad and its tests.
- src/plat/web: KlattPad on the web, with the engine as WebAssembly.
- src/plat/macos: the voices for VoiceOver on macOS, as an app and a speech extension in Swift, over the engine as a static library.
- src/plat/ios: the voices for VoiceOver on iPhone and iPad, from the Mac version's sources.
- src/plat/android: the Android text-to-speech engine: the app in Java, a bridge in C, and the engine as a static library.
- src/plat/linux: the klattara command and its Speech Dispatcher module, for Linux and FreeBSD.
- src/plat/shared: Rust code that the Mac, Android, Linux and web versions include: each voice's own settings, and pronunciation dictionaries that people make themselves.
- src/plat/nvda: the NVDA add-on, its build script and its tests.
- src/data: the pronouncing dictionary, the hand-written additions to it, the letter-to-sound model and the homograph table.
- src/tools: Python tools for measuring clarity and for rebuilding the data.
- src/research: a list of the papers the engine is based on, with where to get each one. The papers themselves are not included.

## Credits

- Dennis Klatt's papers on formant synthesis, segment durations and synthesis by rule are the foundation of the engine. src/research/README.md lists every paper used.
- The CMU Pronouncing Dictionary, by Carnegie Mellon University, under a BSD license.
- The Wikipedia Homograph Data, by Kyle Gorman, Gleb Mazovetskiy and Vitaly Nikolaev, under the Apache 2.0 license. The homograph table is built from it.
- Wikidata, dedicated to the public domain under CC0. The names of monarchs and popes that take a numbered title ("Henry VIII") come from it.
- NV Access, for NVDA and its source code, which the add-on is written against.
- SharpVox, by ByteSizedFox, under the MIT license. Klattara's pitch model is ported from it, with changes listed at the top of src/engine/src/intonation.rs.
- TGSpeechBox, by Tamas Geczy, under the MIT license, where SharpVox ported its pitch filters from, and for the idea of weaker coarticulation in fast speech, which makes consonants clearer.
- Hiroya Fujisaki and Keikichi Hirose, whose 1984 model those filters come from, Fujisaki and Sumio Ohno, who fitted it to English in 1995, and Anthony C. Bartman, for the version of it made of two filters.

The full license texts for the included data are in THIRD-PARTY-NOTICES.txt.

## License

Klattara is released under the MIT License. See the LICENSE file.
