"""The small GraphQL client project_status.py uses: read a PR, find a Project's Status field,
find, add and set an item (spec 0003 step 5, ported from Breach); read each issue's Priority
(priority_sync.py, step 11); read a PR's filing (pr_filing.py, Decision 0071-1); read a PR's
closing issues and review threads (ci/followups/run.py, spec 0057 step 5); nothing more. One instance
per token: GITHUB_TOKEN reads the PR, the App's token writes the Project."""

import json
import urllib.request

API = "https://api.github.com/graphql"

PULL_REQUEST = """
query($owner: String!, $repo: String!, $number: Int!) {
  repository(owner: $owner, name: $repo) {
    pullRequest(number: $number) {
      id
      isDraft
      labels(first: 100) { nodes { name } }
      closingIssuesReferences(first: 50) { nodes { id } }
    }
  }
}"""

PULL_REQUEST_FILING = """
query($owner: String!, $repo: String!, $number: Int!) {
  repository(owner: $owner, name: $repo) {
    pullRequest(number: $number) {
      title
      labels(first: 100) { nodes { name } }
      milestone { number title }
      closingIssuesReferences(first: 50) {
        nodes {
          number
          labels(first: 100) { nodes { name } }
          milestone { number title }
        }
      }
    }
  }
}"""

PULL_REQUEST_REVIEW = """
query($owner: String!, $repo: String!, $number: Int!, $after: String) {
  repository(owner: $owner, name: $repo) {
    pullRequest(number: $number) {
      closingIssuesReferences(first: 50) { nodes { number milestone { number title } } }
      reviewThreads(first: 100, after: $after) {
        pageInfo { hasNextPage endCursor }
        nodes { id isResolved comments(first: 1) { nodes { body url } } }
      }
    }
  }
}"""

PROJECT = """
query($owner: String!, $number: Int!) {
  repositoryOwner(login: $owner) {
    ... on ProjectV2Owner {
      projectV2(number: $number) {
        id
        field(name: "Status") { ... on ProjectV2SingleSelectField { id options { id name } } }
      }
    }
  }
}"""

ITEMS = """
query($id: ID!) {
  node(id: $id) {
    ... on Issue { projectItems(first: 50) { nodes { id project { id } } } }
    ... on PullRequest { projectItems(first: 50) { nodes { id project { id } } } }
  }
}"""

ADD_ITEM = """
mutation($project: ID!, $content: ID!) {
  addProjectV2ItemById(input: {projectId: $project, contentId: $content}) { item { id } }
}"""

SET_STATUS = """
mutation($project: ID!, $item: ID!, $field: ID!, $option: String!) {
  updateProjectV2ItemFieldValue(
    input: {projectId: $project, itemId: $item, fieldId: $field, value: {singleSelectOptionId: $option}}
  ) { projectV2Item { id } }
}"""

PRIORITIES = """
query($owner: String!, $number: Int!, $after: String) {
  repositoryOwner(login: $owner) {
    ... on ProjectV2Owner {
      projectV2(number: $number) {
        items(first: 100, after: $after) {
          pageInfo { hasNextPage endCursor }
          nodes {
            priority: fieldValueByName(name: "Priority") {
              ... on ProjectV2ItemFieldSingleSelectValue { name }
            }
            content {
              ... on Issue {
                number
                body
                repository { nameWithOwner }
                labels(first: 100) { nodes { name } }
              }
            }
          }
        }
      }
    }
  }
}"""


class ProjectClient:
    def __init__(self, token):
        self.token = token

    def _query(self, query, **variables):
        data = json.dumps({"query": query, "variables": variables}).encode()
        request = urllib.request.Request(API, data=data, method="POST")
        request.add_header("Authorization", f"Bearer {self.token}")
        with urllib.request.urlopen(request) as response:
            body = json.load(response)
        if body.get("errors"):
            raise SystemExit(f"GraphQL: {body['errors']}")
        return body["data"]

    def pull_request(self, owner, repo, number):
        pr = self._query(PULL_REQUEST, owner=owner, repo=repo, number=number)["repository"]["pullRequest"]
        return {
            "id": pr["id"],
            "draft": pr["isDraft"],
            "labels": [label["name"] for label in pr["labels"]["nodes"]],
            "closing": [issue["id"] for issue in pr["closingIssuesReferences"]["nodes"]],
        }

    def pull_request_filing(self, owner, repo, number):
        """What pr_filing.py reads: the title, labels, milestone and closing issues."""
        pr = self._query(PULL_REQUEST_FILING, owner=owner, repo=repo, number=number)["repository"]["pullRequest"]
        return {
            "title": pr["title"],
            "labels": [label["name"] for label in pr["labels"]["nodes"]],
            "milestone": pr["milestone"],
            "closing": [
                {
                    "number": issue["number"],
                    "labels": [label["name"] for label in issue["labels"]["nodes"]],
                    "milestone": issue["milestone"],
                }
                for issue in pr["closingIssuesReferences"]["nodes"]
            ],
        }

    def pull_request_review(self, owner, repo, number):
        """What the merge-time job reads by GraphQL: the closing issues, in `Closes #N` order,
        each with `number` and `milestone`; and every review thread, as its first comment."""
        closing, threads, after = None, [], None
        while True:
            pr = self._query(PULL_REQUEST_REVIEW, owner=owner, repo=repo, number=number, after=after)["repository"][
                "pullRequest"
            ]
            if closing is None:
                closing = [
                    {"number": i["number"], "milestone": i["milestone"]} for i in pr["closingIssuesReferences"]["nodes"]
                ]
            page = pr["reviewThreads"]
            for thread in page["nodes"]:
                first = (thread["comments"]["nodes"] or [{}])[0]
                threads.append(
                    {
                        "id": thread["id"],
                        "isResolved": thread["isResolved"],
                        "body": first.get("body") or "",
                        "url": first.get("url") or "",
                    }
                )
            if not page["pageInfo"]["hasNextPage"]:
                return {"closing": closing, "threads": threads}
            after = page["pageInfo"]["endCursor"]

    def project(self, owner, number):
        project = (self._query(PROJECT, owner=owner, number=number)["repositoryOwner"] or {}).get("projectV2")
        if not project or not project.get("field"):
            raise SystemExit(f"No Project {owner}/{number} with a Status field the App can read.")
        field = project["field"]
        return {
            "id": project["id"],
            "field": field["id"],
            "options": {o["name"]: o["id"] for o in field["options"]},
        }

    def item_id(self, project_id, content_id):
        node = self._query(ITEMS, id=content_id)["node"] or {}
        items = (node.get("projectItems") or {}).get("nodes", [])
        return next((item["id"] for item in items if item["project"]["id"] == project_id), None)

    def add_item(self, project_id, content_id):
        return self._query(ADD_ITEM, project=project_id, content=content_id)["addProjectV2ItemById"]["item"]["id"]

    def set_status(self, project_id, item_id, field_id, option_id):
        self._query(
            SET_STATUS,
            project=project_id,
            item=item_id,
            field=field_id,
            option=option_id,
        )

    def priorities(self, owner, number, repo):
        """Each of repo's issues on the Project: number, body, labels and Priority (or None)."""
        items, after = [], None
        while True:
            project = (self._query(PRIORITIES, owner=owner, number=number, after=after)["repositoryOwner"] or {}).get(
                "projectV2"
            )
            if not project:
                raise SystemExit(f"No Project {owner}/{number} the App can read.")
            page = project["items"]
            for node in page["nodes"]:
                issue = node.get("content") or {}
                name = issue.get("repository", {}).get("nameWithOwner", "")
                if name.casefold() != repo.casefold():
                    continue
                items.append(
                    {
                        "number": issue["number"],
                        "body": issue.get("body") or "",
                        "labels": [label["name"] for label in issue["labels"]["nodes"]],
                        "priority": (node.get("priority") or {}).get("name"),
                    }
                )
            if not page["pageInfo"]["hasNextPage"]:
                return items
            after = page["pageInfo"]["endCursor"]
