"""An in-memory stand-in for github_client.GitHubClient, for the tests (ported from Breach)."""


class FakeClient:
    def __init__(self):
        self.labels = []
        self.milestones = {}
        self.records = {}
        self.parents = {}
        self.created_labels = []
        self.created_milestones = []
        self.comments = []
        self.sub_issues = []
        self.pulls = {}
        self.blocking = {}
        self.heads = {}
        self.closed_pulls = []
        self.deleted_branches = []

    def add_pull_request(self, number, html_url, body="", comments=(), threads=(), closing=()):
        """A PR to read: its body, issue comments, review threads and closing issues."""
        self.pulls[number] = {
            "pull": {"number": number, "html_url": html_url, "body": body},
            "comments": [dict(c) for c in comments],
            "review": {"closing": [dict(i) for i in closing], "threads": [dict(t) for t in threads]},
        }

    def add_issue(self, title, body="", labels=(), number=None, milestone=None):
        number = number if number is not None else 1000 + len(self.records)
        self.records[number] = {
            "number": number,
            "title": title,
            "body": body,
            "state": "open",
            "state_reason": None,
            "labels": list(labels),
            "milestone": milestone,
        }
        return number

    def list_labels(self):
        return list(self.labels)

    def create_label(self, name, color, description):
        self.created_labels.append(name)
        self.labels.append(name)

    def list_milestones(self):
        return dict(self.milestones)

    def create_milestone(self, title):
        self.created_milestones.append(title)
        self.milestones[title] = len(self.milestones) + 1
        return self.milestones[title]

    def list_issue_records(self):
        """Newest first, as GitHub lists them."""
        return [dict(self.records[n]) for n in sorted(self.records, reverse=True)]

    def create_issue(self, title, body, labels, milestone):
        return self.add_issue(title, body, labels, milestone=milestone)

    def close_issue(self, number, reason):
        self.records[number].update(state="closed", state_reason=reason)

    def comment(self, number, body):
        self.comments.append((number, body))

    def add_sub_issue(self, parent, child):
        if child in self.parents:
            raise ValueError(f"#{child} already has a parent")
        self.parents[child] = parent
        self.sub_issues.append((parent, child))

    def issues_labelled(self, name):
        return [record for record in self.list_issue_records() if name in record["labels"]]

    def pull_request_head(self, number):
        return self.heads[number]

    def close_pull_request(self, number):
        if number not in self.closed_pulls:
            self.closed_pulls.append(number)

    def delete_branch(self, name):
        if name not in self.deleted_branches:
            self.deleted_branches.append(name)

    def pull_request(self, number):
        return dict(self.pulls[number]["pull"])

    def issue_comments(self, number):
        """Seeded PR comments, then every comment posted through `comment` (read back)."""
        read = [dict(c) for c in self.pulls.get(number, {}).get("comments", [])]
        return read + [{"body": body} for target, body in self.comments if target == number]

    def issue(self, number):
        return dict(self.records[number])

    def issues_blocking(self, number):
        """The issues this one blocks (issue dependencies)."""
        return [dict(self.records[n]) for n in self.blocking.get(number, [])]

    def pull_request_review(self, owner, repo, number):
        review = self.pulls[number]["review"]
        return {"closing": [dict(i) for i in review["closing"]], "threads": [dict(t) for t in review["threads"]]}
