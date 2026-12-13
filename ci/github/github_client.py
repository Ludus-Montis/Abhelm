"""The small REST client sync.py and priority_sync.py use (ported from Breach): list and
create labels, milestones and issues, close and comment on an issue, add a sub-issue, add
and remove an issue's labels, set its milestone, read and open or close a milestone, list a PR's changed files;
read a PR, its issue comments and the issues carrying a label (ci/followups/run.py); nothing more."""

import json
import re
import time
import urllib.error
import urllib.parse
import urllib.request

API = "https://api.github.com"
NEXT_LINK = re.compile(r'<([^>]+)>;\s*rel="next"')
# GitHub's secondary rate limit: a second between writes.
WRITE_PAUSE = 1.0


class GitHubClient:
    def __init__(self, repo, token):
        self.base = f"{API}/repos/{repo}"
        self.token = token
        self._ids = {}

    def _request(self, method, url, payload=None):
        if method != "GET":
            time.sleep(WRITE_PAUSE)
        data = json.dumps(payload).encode() if payload is not None else None
        request = urllib.request.Request(url, data=data, method=method)
        request.add_header("Authorization", f"Bearer {self.token}")
        request.add_header("Accept", "application/vnd.github+json")
        request.add_header("X-GitHub-Api-Version", "2022-11-28")
        with urllib.request.urlopen(request) as response:
            link = NEXT_LINK.search(response.headers.get("Link", ""))
            return json.load(response), link.group(1) if link else None

    def _list(self, path):
        url, items = f"{self.base}/{path}{'&' if '?' in path else '?'}per_page=100", []
        while url:
            page, url = self._request("GET", url)
            items.extend(page)
        return items

    def list_labels(self):
        return [label["name"] for label in self._list("labels")]

    def create_label(self, name, color, description):
        self._request(
            "POST",
            f"{self.base}/labels",
            {"name": name, "color": color, "description": description},
        )

    def list_milestones(self):
        return {m["title"]: m["number"] for m in self._list("milestones?state=all")}

    def create_milestone(self, title):
        return self._request("POST", f"{self.base}/milestones", {"title": title})[0]["number"]

    def list_issue_records(self):
        """Every issue (not PR), open or closed, once."""
        return [
            {
                "number": i["number"],
                "title": i["title"],
                "body": i.get("body") or "",
                "state": i["state"],
            }
            for i in self._list("issues?state=all")
            if "pull_request" not in i
        ]

    def create_issue(self, title, body, labels, milestone):
        payload = {
            "title": title,
            "body": body,
            "labels": labels,
            "milestone": milestone,
        }
        issue = self._request("POST", f"{self.base}/issues", payload)[0]
        self._ids[issue["number"]] = issue["id"]
        return issue["number"]

    def close_issue(self, number, reason):
        self._request(
            "PATCH",
            f"{self.base}/issues/{number}",
            {"state": "closed", "state_reason": reason},
        )

    def comment(self, number, body):
        self._request("POST", f"{self.base}/issues/{number}/comments", {"body": body})

    def add_sub_issue(self, parent, child):
        if child not in self._ids:
            self._ids[child] = self._request("GET", f"{self.base}/issues/{child}")[0]["id"]
        self._request(
            "POST",
            f"{self.base}/issues/{parent}/sub_issues",
            {"sub_issue_id": self._ids[child]},
        )

    def add_labels(self, number, names):
        self._request("POST", f"{self.base}/issues/{number}/labels", {"labels": list(names)})

    def remove_label(self, number, name):
        self._request(
            "DELETE",
            f"{self.base}/issues/{number}/labels/{urllib.parse.quote(name, safe='')}",
        )

    def get_milestone(self, number):
        m = self._request("GET", f"{self.base}/milestones/{number}")[0]
        return {key: m[key] for key in ("number", "title", "state", "open_issues", "closed_issues")}

    def list_spec_milestones(self):
        return [
            {key: m[key] for key in ("number", "title", "state", "open_issues", "closed_issues")}
            for m in self._list("milestones?state=all")
            if m["title"].startswith("Spec ")
        ]

    def set_milestone_state(self, number, state):
        self._request("PATCH", f"{self.base}/milestones/{number}", {"state": state})

    def set_milestone(self, number, milestone):
        """An issue's or a PR's milestone, by milestone number."""
        self._request("PATCH", f"{self.base}/issues/{number}", {"milestone": milestone})

    def pull_files(self, number):
        """(filename, patch) per changed file; patch is None for a binary or huge diff."""
        return [(f["filename"], f.get("patch")) for f in self._list(f"pulls/{number}/files")]

    def pull_request(self, number):
        """A PR's number, link and body."""
        pr = self._request("GET", f"{self.base}/pulls/{number}")[0]
        return {"number": pr["number"], "html_url": pr["html_url"], "body": pr.get("body") or ""}

    def pull_request_head(self, number):
        """The name of the branch a PR is opened from."""
        return self._request("GET", f"{self.base}/pulls/{number}")[0]["head"]["ref"]

    def close_pull_request(self, number):
        self._request("PATCH", f"{self.base}/pulls/{number}", {"state": "closed"})

    def delete_branch(self, name):
        """Delete a branch; one that is already gone is fine."""
        try:
            self._request("DELETE", f"{self.base}/git/refs/heads/{urllib.parse.quote(name, safe='/')}")
        except urllib.error.HTTPError as error:
            if error.code not in (404, 422):
                raise

    def issue_comments(self, number):
        """A PR's or an issue's comments, oldest first: link, body and times."""
        return [
            {key: c.get(key) for key in ("html_url", "body", "created_at", "updated_at")}
            for c in self._list(f"issues/{number}/comments")
        ]

    def issues_labelled(self, name):
        """Every issue (not PR), open or closed, carrying the label `name`."""
        return [
            {"number": i["number"], "title": i["title"], "body": i.get("body") or "", "state": i["state"]}
            for i in self._list(f"issues?state=all&labels={urllib.parse.quote(name, safe='')}")
            if "pull_request" not in i
        ]

    def issue(self, number):
        """One issue's number, body, state and label names."""
        i = self._request("GET", f"{self.base}/issues/{number}")[0]
        return _issue_record(i)

    def issues_blocking(self, number):
        """The issues this one blocks (issue dependencies)."""
        return [_issue_record(i) for i in self._list(f"issues/{number}/dependencies/blocking")]


def _issue_record(i):
    return {
        "number": i["number"],
        "title": i["title"],
        "body": i.get("body") or "",
        "state": i["state"],
        "labels": [label["name"] for label in i.get("labels", [])],
    }
