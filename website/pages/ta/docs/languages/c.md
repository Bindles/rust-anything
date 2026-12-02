---
title: "C"
description: "original பெயர்கள் கொண்ட extern \"C\" functions மற்றும் ஒரு header-க்கு பின்னாடி ஒரு C file-ஐ Rust-க்கு port பண்ணுங்க."
---

# C

| | |
| --- | --- |
| Unit | ஒரு `.c` file |
| Bridge | original பெயர்களோட `extern "C"` functions மற்றும் ஒரு header |
| Record மற்றும் replay செய்றது | shared library-ஆ compile பண்ணப்பட்ட original, ctypes வழியா call பண்ணப்பட்டு, ஒரு case-க்கு ஒரு fork |
| தேவைப்படுவது | Linux அல்லது macOS-ல் ஒரு C compiler மற்றும் Python 3.9+ (ctypes). ஒவ்வொரு case-ம் fork மூலம் உருவாக்கிய child process-ல் ஓடும். Windows-ல் fork இல்லாததால் WSL பயன்படுத்தணும். |
| நிலை | ஒரு facade-க்கு பின்னாடி glibc-ல verify செய்யப்பட்டது: ஒரு undefined-behavior case-ஐ நீக்கின பிறகு 1,859/1,859, gate pass ஆகுது |

C-க்கு batch classes கிடைக்காது.

## Crashes மற்றும் undefined behavior

ஒரு C function-ஓட contract-க்கு வெளியில உள்ள inputs (`isalpha(INT_MAX)`) segfault ஆகலாம். C driver ஒவ்வொரு case-ஐயும் ஒரு forked child-ல run பண்ணி `crash: SIGSEGV`-ன்னு record பண்ணும்; C-யோட behavior undefined-ஆ இருக்கிறதால, அங்க எந்த port behavior-ஐயும் `diff` ஏத்துக்கும். Crash ஆகாத undefined behavior (`ispunct(1000)` glibc-யோட table-ஐ தாண்டி படிச்சு 1 return பண்ணுது)-க்கு இன்னும் built-in marker இல்ல: அப்படிப்பட்ட case கையால `cases.jsonl`-ல இருந்து நீக்கப்படும்.

## இதை நீங்க port பண்ணணுமா?

பெரும்பாலும் வேண்டாம், எங்க வேண்டாம்னு `analyze` சொல்லிடும். Hardware registers-ஐ தொடுற, அதோட compiler-ஓட type sizes அல்லது memory layout-ஐ நம்பியிருக்கிற, அல்லது inline assembly பயன்படுத்துற (`volatile`, bitfields, packed structs, `__asm__`, addresses-ஆ cast பண்ணப்பட்ட integers) C code "keep in C"-ன்னு mark பண்ணப்படும்: உங்க machine-ல எடுத்த recording target-ஐ பத்தி எதையும் நிரூபிக்காது, மேலும் நிலையான driver அல்லது firmware code-ஐ rewrite பண்றதால பெரிய பலன் இல்ல. அதைச் சுத்தியிருக்கிற portable logic (parsing, protocols, data handling) தான் நல்லா நகரும்.

## வரம்புகள்

- **Buffers pass பண்ற APIs.** C bridge scalars மற்றும் `const char *` மட்டும் தான் எடுத்துட்டுப் போகும். `char *out, size_t *outlen` அல்லது ஒரு state struct எடுத்துக்கிற functions காரணத்தோட C-லயே இருக்கும்.
- **Macros.** Macros வழியா define பண்ணப்பட்ட functions parser-ஐ errors report பண்ண வைக்கும், plan அந்த units-ஐ partial-ன்னு mark பண்ணும்.

## வேகம்

இங்க எந்த crossing-உம் இல்ல: Rust code நேரடியா C code கூட ஒப்பிடப்படும். glibc facade-ல, `bench` மொத்தமா 0.87x அளந்தது: ctype 1.1-1.4x வேகம், glibc-யோட tune பண்ணப்பட்ட `strtod`, `strspn`, `strcmp` 0.5-0.7x.

விவரங்கள்: [ஆறு மொழிகள்](/docs/real-world/six-languages).
