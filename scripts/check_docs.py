"""Check documentation links, release examples, and README Rust blocks."""

import json
from pathlib import Path
import re
import subprocess
from urllib.parse import unquote, urlsplit


ROOT = Path(__file__).resolve().parents[1]
REPOSITORY_FILES = "https://github.com/YagirProtect/Rust-Yaguid-Lib/blob/master/"


def anchors(content: str) -> set[str]:
    result = set(re.findall(r'<a\s+id="([^"]+)"', content))
    counts: dict[str, int] = {}
    for heading in re.findall(r"^#{1,6}\s+(.+)$", content, re.MULTILINE):
        slug = re.sub(r"[^\w\- ]", "", heading.lower()).replace(" ", "-")
        count = counts.get(slug, 0)
        result.add(slug if count == 0 else f"{slug}-{count}")
        counts[slug] = count + 1
    return result


def check_links() -> list[str]:
    errors = []
    pages = [ROOT / "README.md", ROOT / "CHANGELOG.md", *sorted((ROOT / "docs").glob("*.md"))]
    for page in pages:
        text = page.read_text(encoding="utf-8-sig")
        for match in re.finditer(r"!?\[[^\]]*\]\(([^\s)]+)\)", text):
            address = match.group(1)
            base = page.parent
            if address.startswith(REPOSITORY_FILES):
                address = address.removeprefix(REPOSITORY_FILES)
                base = ROOT
            target = urlsplit(address)
            if target.scheme or target.netloc:
                continue
            destination = base / unquote(target.path) if target.path else page
            line = text.count("\n", 0, match.start()) + 1
            label = f"{page.relative_to(ROOT)}:{line}: {match.group(1)}"
            if not destination.is_file():
                errors.append(f"Missing file: {label}")
            elif target.fragment and destination.suffix == ".md":
                if unquote(target.fragment) not in anchors(destination.read_text(encoding="utf-8-sig")):
                    errors.append(f"Missing anchor: {label}")
    print(f"Checked links in {len(pages)} Markdown pages.", flush=True)
    return errors


def check_metadata(readme: str) -> list[str]:
    manifest = (ROOT / "Cargo.toml").read_text(encoding="utf-8-sig")
    version = re.search(r'^version = "([^"]+)"', manifest, re.MULTILINE).group(1)
    errors = []
    for dependency in re.findall(r"^yaguid\s*=\s*(.+)$", readme, re.MULTILINE):
        value = re.search(r'"([^"]+)"', dependency)
        if not value or value.group(1) != version or "path =" in dependency:
            errors.append(f"README dependency does not match release {version}: {dependency}")
    for filename in ("LICENSE", "CHANGELOG.md", "docs/release.md"):
        if not (ROOT / filename).is_file():
            errors.append(f"Missing release file: {filename}")
    return errors


def check_examples(readme: str, with_uuid: bool) -> None:
    label = "uuid" if with_uuid else "numeric"
    output = ROOT / "target" / "readme-checks"
    output.mkdir(parents=True, exist_ok=True)
    command = ["cargo", "build", "--locked", "--no-default-features", "--message-format=json",
               "--target-dir", str(output / "build")]
    if with_uuid:
        command.extend(["--features", "uuid"])
    result = subprocess.run(command, cwd=ROOT, capture_output=True, text=True, check=True)
    artifacts = [json.loads(line) for line in result.stdout.splitlines() if line.startswith("{")]
    artifact = next(
        item for item in artifacts
        if item.get("reason") == "compiler-artifact" and item["target"]["name"] == "yaguid"
    )
    library = next(Path(name) for name in artifact["filenames"] if name.endswith(".rlib"))
    source = readme
    if not with_uuid:
        # UUID examples are checked separately with the feature enabled.
        source = re.sub(
            r"```(rust[^\n]*|compile_fail)\n(.*?)\n```",
            lambda match: "" if re.search(r"\bUuid\b", match.group(2)) else match.group(0),
            source,
            flags=re.DOTALL,
        )
    page = output / f"{label}.md"
    page.write_text(source, encoding="utf-8")
    print(f"Checking README examples ({label}).", flush=True)
    subprocess.run(
        ["rustdoc", "--test", str(page), "--edition=2024", "--extern", f"yaguid={library}",
         "-L", f"dependency={library.parent}", "-L", f"dependency={library.parent / 'deps'}"],
        cwd=ROOT,
        check=True,
    )


def main() -> int:
    readme = (ROOT / "README.md").read_text(encoding="utf-8-sig")
    errors = check_links() + check_metadata(readme)
    if errors:
        print("\n".join(errors))
        return 1
    for with_uuid in (False, True):
        check_examples(readme, with_uuid)
    print("Documentation checks passed.")
    return 0


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except subprocess.CalledProcessError as error:
        if error.stderr:
            print(error.stderr)
        raise SystemExit(error.returncode)
