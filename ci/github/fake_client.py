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
