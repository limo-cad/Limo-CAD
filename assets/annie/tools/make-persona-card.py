"""Export the persona rehearsal card and update the workbench examples."""

import base64
import json
from pathlib import Path
import re
import struct
import zlib

LIBRARY = Path(__file__).resolve().parents[1]
PERSONA = LIBRARY / "persona"
SPRITE = LIBRARY.parents[1] / "docs/agentic/annie-concepts/v2/annie-sprite.png"
PNG_SIGNATURE = b"\x89PNG\r\n\x1a\n"


def read_json(path):
    return json.loads(path.read_text(encoding="utf-8"))


def export_card(profile, expert, cases):
    profile["system_prompt"] = expert
    profile["mes_example"] = "\n\n".join(
        f"<START>\n{{{{user}}}}: {case['evidence']} {case['question']}\n"
        f"{{{{char}}}}: {case['response']}"
        for case in cases
    )
    card = {"spec": "chara_card_v2", "spec_version": "2.0", "data": profile}
    return (json.dumps(card, ensure_ascii=False, indent=2) + "\n").encode("utf-8")


def embed_card(sprite, card):
    if sprite[:8] != PNG_SIGNATURE or sprite[12:16] != b"IHDR":
        raise ValueError("Expected the approved PNG sprite")
    end_of_header = 8 + 12 + int.from_bytes(sprite[8:12], "big")
    chunk = b"tEXtchara\0" + base64.b64encode(card)
    metadata = struct.pack(">I", len(chunk) - 4) + chunk
    metadata += struct.pack(">I", zlib.crc32(chunk))
    return sprite[:end_of_header] + metadata + sprite[end_of_header:]


def update_workbench(cases):
    path = PERSONA / "workbench.html"
    html = path.read_text(encoding="utf-8")
    fixture = json.dumps(cases, ensure_ascii=False, separators=(",", ":"))
    fixture = fixture.replace("<", "\\u003c")
    updated, count = re.subn(
        r'(<script type="application/json" id="fixture-data">).*?(</script>)',
        lambda match: match[1] + fixture + match[2],
        html,
        count=1,
        flags=re.DOTALL,
    )
    if count != 1:
        raise ValueError("Workbench fixture script is missing")
    path.write_text(updated, encoding="utf-8", newline="\n")


def main():
    cases = read_json(PERSONA / "cases.json")["cases"]
    profile = read_json(PERSONA / "profile.json")
    expert = (PERSONA / "engineering.md").read_text(encoding="utf-8").strip()
    card = export_card(profile, expert, cases)
    (PERSONA / "annie-card.json").write_bytes(card)
    (PERSONA / "annie-card.png").write_bytes(embed_card(SPRITE.read_bytes(), card))
    update_workbench(cases)


if __name__ == "__main__":
    main()
