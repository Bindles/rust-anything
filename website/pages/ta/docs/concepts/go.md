---
title: "Slow-ஆ இருக்கிற பகுதி மட்டும்"
description: "ஒரு slow command அதிக நேரம் செலவழிக்கிற அந்த ஒரு function-ஐ மட்டும் go port பண்ணி, check பண்ணி, record ஆன எல்லா cases-உம் match ஆன பிறகே அதை on பண்ணும்."
---

# Slow-ஆ இருக்கிற பகுதி மட்டும்

நீங்க முழு app-ஐயும் port பண்ண வேண்டியதில்ல. ரொம்ப slow-ஆ இருக்கிற ஒரு command-க்கு நேரா `go`-வை point பண்ணுங்க; அதுல எங்க அதிக நேரம் போகுதோ அந்த ஒரு function-ஐ மட்டும் இது port பண்ணும்:

```sh
rust-anything go --agent claude -- python3 app.py
```

| படி | `go` என்ன பண்ணும் |
| --- | --- |
| Profile | அந்த மொழியோட profiler கீழ command-ஐ run பண்ணும் ([Profile மற்றும் analyze](/docs/concepts/analyze)) |
| Pick | Arguments வாங்குற portable unit-ஓட வெளிப்புற exported function: உள்ள இருக்கிற சின்ன call இல்ல, வெளிய இருக்கிற loop-ஐத் தேர்ந்தெடுக்கும். `profile` எங்க batch பண்ணச் சொல்லுதோ, அங்க `--batch` வச்சு bridge பண்ணும் ([Batches மற்றும் hot paths](/docs/concepts/batches)). வேற function வேணும்னா `--function` கொடுத்து தேர்ந்தெடுக்கலாம் |
| Bridge | அந்த ஒரு function-ஐ மட்டும் `rust/<function>-rs`-ல bridge பண்ணும்; அந்த unit-ல இருக்கிற மத்த functions original-லயே இருக்கும் |
| Record | Generate ஆன cases கூடவே, அந்த command உண்மையில செய்யற calls-ஐயும் record பண்ணும் |
| Port | `TASK.md` எழுதி `src/port.rs`-ஐ agent கிட்ட கொடுக்கும்: `claude`, `codex`, அல்லது stdin-ல prompt படிக்கிற எந்த command வேணாலும் இருக்கலாம். Fail ஆகுற cases திரும்பவும் அதுக்குப் போகும், `--rounds` turns வரைக்கும். `--agent` கொடுக்கலன்னா இங்கயே நின்னுரும்; நீங்களே port பண்ணிட்டு அதே command-ஐத் திரும்ப run பண்ணுங்க |
| Check | Build, [diff](/docs/concepts/diff), [gate](/docs/concepts/gate) மற்றும் [bench](/docs/concepts/bench) |
| Switch on | TS/JS மற்றும் Python-க்கு, எல்லா cases-உம் match ஆகி, gate pass ஆகி, callers call பண்ணும்போது port original-ஐ விட மெதுவா இல்லாதபோது மட்டும் `enable` பண்ணும் ([On மற்றும் off பண்ணுங்க](/docs/concepts/switch)). Go, Java மற்றும் Ruby-க்கு, எல்லா cases-உம் match ஆகி gate pass ஆனதும் நின்னுடும்; shadow module-ஐ switch பண்ண `rust-anything shadow`-ஐ சொல்லும். ஒவ்வொரு item-க்கும் ஒரு தடவை call ஆகுற சின்ன function வழக்கமா மெதுவாதான் இருக்கும்: அப்போ `go` அதை off பண்ணி வச்சுட்டு, loop-ல இருந்து call பண்ண வேண்டிய batch class-ஐயோ, இல்ல சேர்த்து port பண்ண வேண்டிய caller-ஐயோ சொல்லும் |

அப்புறம் pull request-க்காக அதை அளந்து பாருங்க:

```sh
rust-anything report rust/dedupe-rs     # rust/dedupe-rs/report/REPORT.md மற்றும் card.svg
rust-anything disable rust/dedupe-rs    # byte-க்கு-byte பழைய original-க்கே திரும்பிடும்
```

`report` build பண்ணி, `diff` மற்றும் `bench` run பண்ணி, match ஆன recorded cases, call செலவு உட்பட கிடைச்ச speedup, fallback rate, unit on-ஆ இருக்கா இல்லையா, அப்புறம் machine-உம் அதோட core எண்ணிக்கையும் சேர்த்து எழுதிடும்.

இதை [`tests/fixtures/go-fuzzy`](https://github.com/erkamyaman/rust-anything/tree/main/tests/fixtures/go-fuzzy) (ஒரு Python dedupe; இங்க உள் `levenshtein`-ஐ விட வெளி `dedupe`-ஐ `go` தேர்ந்தெடுக்கும்) அல்லது [`tests/fixtures/go-search-ts`](https://github.com/erkamyaman/rust-anything/tree/main/tests/fixtures/go-search-ts) (ஒரு loop-ல call ஆகுற TypeScript leaf; இதை `go` batch வச்சு bridge பண்ணும்)-ல try பண்ணிப் பாருங்க.
