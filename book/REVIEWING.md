# Reviewing a translation

Thank you for reading a *Rust for Everyone* translation. Every translation is an **AI-assisted draft**. Each was written by one AI agent, then read through twice by two others, who compared it with the English. Nobody who speaks the language natively has reviewed it yet, and the AI reviewers could not look anything up. Their notes about "what the Rust community in your language already says" are **from memory and may be wrong**. You are the check.

## How to help

1. Read **Chapter 4 (ownership)** and **Chapter 5 (borrowing)** first. If a beginner misunderstands those, the book has failed. Then read the welcome chapter.
2. Look at the questions for your language below. They are the choices the reviewers were least sure about, most important first.
3. Open an issue or a pull request. Say the file, quote the sentence, and say what you would write. A short note is enough.
4. Please do not change code, commands, program output or compiler errors. They stay in English in every language.

When a native speaker has reviewed a language, its draft note is removed.

## Questions that apply to every language

- Is the word for **ownership** the one programmers use, and is it free of an everyday meaning that would mislead? (For example "possession" versus "property" in some languages.)
- Is the pair **borrow / lend** clear, so that the owner "lends" and the function "borrows"?
- In the permissions picture (chapter 5), the three permissions are read, write and **own**. Does the word for the third one cause confusion with the word for ownership itself?
- Do **reader** and **writer** (the rule: many readers, or one writer, never both) read as "a reference that reads" and not as "a person who reads the book"?
- Does the word for **drop** (a value is dropped) stay apart from the word for **free** (the memory is freed)?

## Language by language

**Türkçe (tr).** Stack/heap as *yığın*/*öbek*: some Turkish texts use *yığıt* for stack and *yığın* for heap. *Yok etmek* for drop. *Okuyan / yazan* for reader and writer. *Yaşam süresi* or *ömür* for lifetime. *Trait sınırı* or *trait kısıtı*.

**Українська (uk).** *Скинути / скидання* for drop (everyday meaning "reset"). *Позичання* versus *запозичення* for borrowing. *Обмеження трейтом* for trait bound, and *трейт* versus *типаж*. The own permission *володіти* repeats the word for ownership (*володіння*).

**简体中文 (zh).** *读者 / 写者* for reader and writer (also means a book's reader). *特征* versus *特质* versus leaving `trait` in English. *拥有* as the own permission. *共享引用* versus *不可变引用*. *丢弃* for drop.

**Русский (ru).** *Типаж* versus *трейт*: the glossary forbids *трейт*, but learners meet it on forums. *Удалять* for drop next to *освобождать* for memory. *Владеть* as a permission. *Область видимости* for scope.

**日本語 (ja).** *共有参照* versus *不変参照*. The cheat sheet says *共有借用 / 可変借用*. *読み手 / 書き手* for reader and writer. Whether *所有する権限* is clear next to *所有権*.

**العربية (ar, right to left).** There is no widely used Arabic Rust vocabulary, so judge for clarity. *الاستعارة* versus *الاقتراض* for borrow. *إسقاط* for drop. *توقف طارئ* for panic. *مدة الحياة* for lifetime. *التملّك* as the own permission. *المترجم* versus *المُصرِّف* for compiler. Also check that the page reads correctly right to left, with code kept left to right.

**हिन्दी (hi).** *उधार लेना* for borrow (is it "borrow and return", or "credit and debt"?). The own permission uses the word *ओनर*. *ओनर वाला मान* for "owned value" is clumsy. *सीक्वेंस* versus *क्रम*. English technical words are kept in Devanagari spelling: check that this matches how Indian programmers talk.

**Español (es).** *Montículo* versus *montón* for heap. *Descartar* for drop. *Poseer* as the permission next to *propietario*. *Movimiento* for move. *Segmento* for slice. *Array* versus *arreglo*. *Ámbito* versus *alcance*.

**Português (Brasil) (pt).** *Posse* for ownership (alternatives: *propriedade*, or keeping *ownership*). *Heap* kept in English: feminine (*a heap*) or masculine (*o heap*)? *Pegar emprestado / empréstimo*. *Restrição de trait* versus *limite de trait*. *Possuir* as the own permission.

**Français (fr).** *Possession* for ownership (alternatives: *propriété*, or keeping *ownership*, which the French Rust book is said to keep). *Détruire* for drop. *Contrainte de trait*. *Rédacteur* for writer. Gender of `crate` (feminine), `trait` and the type names. *Vous* versus *tu*. The no-break spaces before `; : ! ? %`.

**Deutsch (de).** *Besitz / Besitzer* for ownership. In German law *Besitz* is possession and *Eigentum* is ownership, so a native speaker may find *Besitz* backwards. The alternatives are *Eigentum / Eigentümer*, or keeping *Ownership*. If it changes, many sentences change from *besitzt* to *gehört*. *Ausleihe* for borrowing (can also mean a library desk). The mix of the noun *Move* and the verb *verschieben*. *Verwerfen* for drop. *Panic* as a feminine loan word. *Du* register.

**한국어 (ko).** *복제* versus *클론* for clone. *공유 참조자* versus *불변 참조자*. *읽는 쪽 / 쓰는 쪽* for reader and writer (check that *쓰는* means "writes", not "uses"). *에러* versus *오류*. *비정상 종료* for a crash. The *-ㅂ니까?* question form in running text is formal. Check the particles after English words and code.

**Bahasa Indonesia (id).** *Mutabel / imutabel* for mutable. *Lingkup* versus *cakupan* for scope. *Irisan* for slice (also means set intersection). *Kepemilikan / peminjaman / referensi*. *Dibuang* for drop. The permission *milik*. *Kamu* register.

**Tiếng Việt (vi).** *Quyền hạn (đọc, ghi, sở hữu)* for the permissions next to *quyền sở hữu* for ownership. *Khả biến / bất biến* for mutable and immutable. *Di chuyển* for move and *hủy* for drop. *Thời gian sống* versus *vòng đời* for lifetime. *Heap* kept as a loan word. Note that figure labels use shorter forms (for example *Sở hữu*) than the text.
