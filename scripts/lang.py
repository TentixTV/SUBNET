"""Builds the language files of the app from lang/<code>.tsv (German, tab, translation).
   py scripts/lang.py            writes the .po files and lists what is still missing
Texts without a translation show the English one. English itself is kept by hand in both files."""
import re
import sys
from pathlib import Path

LANG = Path(__file__).parent.parent / "crates/subnet-native/lang"
ENTRY = re.compile(r'(?:msgctxt "((?:[^"\\]|\\.)*)"\n)?msgid "((?:[^"\\]|\\.)+)"\nmsgstr "((?:[^"\\]|\\.)*)"')


def tsv(code):
    lines = (LANG / f"{code}.tsv").read_text(encoding="utf-8").splitlines()
    return dict(line.split("\t", 1) for line in lines if "\t" in line)


if __name__ == "__main__":
    po = ENTRY.findall((LANG / "en/LC_MESSAGES/subnet-native.po").read_text(encoding="utf-8"))
    english = tsv("en")
    for file in sorted(LANG.glob("*.tsv")):
        code = file.stem
        if code == "en":
            continue
        words = tsv(code)
        broken = [de for de, x in words.items() if de.count("{") != x.count("{") or de.count("\\n") != x.count("\\n")]
        out = [f'msgid ""\nmsgstr ""\n"Language: {code}\\n"\n"Content-Type: text/plain; charset=UTF-8\\n"\n']
        for context, de, en in po:
            # a text with a context has its own line: "context|text"
            text = words.get(f"{context}|{de}" if context else de, words.get(de, en))
            text = re.sub(r'(?<!\\)"', r'\\"', text)
            out.append((f'msgctxt "{context}"\n' if context else "") + f'msgid "{de}"\nmsgstr "{text}"\n')
        target = LANG / code / "LC_MESSAGES/subnet-native.po"
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text("\n".join(out), encoding="utf-8", newline="\n")
        missing = [de for de in dict.fromkeys([*(p[1] for p in po), *english]) if de not in words]
        print(f"{code}: {len(words)} texts, {len(missing)} in English, broken: {broken}")
        if broken:
            sys.exit(1)
