"""The Metrics tab (spec 0003 step 8): the Gate 1 metrics of each push to `main` (step 3's
history record, the `gate1-metrics` artifact), newest first: tests, line coverage per crate,
clippy warnings and files over the size limit."""
from html import escape

from page import layout


def _coverage(lines: dict) -> str:
    if not lines.get("instrumented"):
        return "–"
    return f"{100 * lines['covered'] / lines['instrumented']:.1f}%"


def _crate(directory: str) -> str:
    return directory.rstrip("/").rsplit("/", 1)[-1]


def pages(runs: list) -> dict:
    """{folder under the site: page} for the tab; <runs> newest first, each
    {"date", "commit", "metrics"}."""
    if not runs:
        body = '<p class="empty">No metrics history yet.</p>'
    else:
        crates = sorted({d for run in runs for d in run["metrics"].get("coverage", {})})
        head = "".join(f"<th>{escape(_crate(d))}</th>" for d in crates)
        rows = []
        for run in runs:
            metrics = run["metrics"]
            coverage = metrics.get("coverage", {})
            cells = "".join(f"<td>{_coverage(coverage.get(d, {}))}</td>" for d in crates)
            rows.append(
                f"<tr><td>{escape(run['date'][:10])}</td><td><code>{escape(run['commit'][:7])}"
                f"</code></td><td>{len(metrics.get('tests', []))}</td>{cells}"
                f"<td>{metrics.get('warnings', '–')}</td><td>{metrics.get('long_files', '–')}</td>"
                "</tr>"
            )
        body = (
            '<div class="table"><table><thead><tr><th>Date</th><th>Commit</th><th>Tests</th>'
            f"{head}<th>Clippy warnings</th><th>Files over 300 lines</th></tr></thead>"
            f"<tbody>{''.join(rows)}</tbody></table></div>"
            "<p>Line coverage per crate. Each push to <code>main</code> keeps its metrics for "
            "90 days.</p>"
        )
    return {"metrics": layout("Metrics", "metrics", "<h1>Metrics</h1>" + body)}
