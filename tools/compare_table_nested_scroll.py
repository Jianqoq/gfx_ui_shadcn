"""Compare wheel ownership and focus reveal in nested native and browser Tables."""
import json
from pathlib import Path


def compare():
    artifacts = Path(__file__).resolve().parent.parent / "artifacts"
    browser = json.loads((artifacts / "browser-table-nested-scroll.json").read_text(encoding="utf-8"))
    checks = 0
    max_scroll_delta = 0.0
    problems = []
    for style in ("nova", "vega"):
        native = json.loads((artifacts / f"native-table-nested-scroll-{style}.json").read_text(encoding="utf-8"))
        for mode in ("light", "dark"):
            expected = browser[style][mode]["trace"]
            actual = native[mode]["trace"]
            assert actual.keys() == expected.keys(), (style, mode)
            for name, witness in expected.items():
                step = actual[name]
                label = f"{style} {mode} {name}"
                for part in ("focus", "expanded"):
                    if step[part] != witness[part]:
                        problems.append(f"{label} {part}: {step[part]} vs {witness[part]}")
                for port in ("inner", "outer"):
                    a, b = step[port]["offset"], witness[port]["offset"]
                    delta = max(abs(x - y) for x, y in zip(a, b, strict=True))
                    if delta > 1.0:
                        problems.append(f"{label} {port}: offset {a} vs {b}")
                    max_scroll_delta = max(max_scroll_delta, delta)
                checks += 1
    assert not problems, "\n".join(problems)
    print(f"Nested Table: {checks} wheel/focus checks, {max_scroll_delta:.4f}px maximum offset delta")


if __name__ == "__main__":
    compare()
