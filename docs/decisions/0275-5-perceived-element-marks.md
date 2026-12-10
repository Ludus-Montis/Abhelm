# Decision 0275-5: Seen-but-not-known elements show; `?` means seen but not understood

- **Status:** accepted
- **Date:** 2026-12-10
- **Issue:** #275
- **Authorised by:** owner (@SSidey), design round on #278 and #275; merging this PR authorises it
- **Supersedes:** Decision 0137-5, point 3's open mark (the rest of 0137-5 stands)

## Decision
1. An element the character perceives on a percept now but holds no fact about (the giant
   rat's fur, the snake's scales) shows with a fifth mark, **visible**, styled apart (for
   example green). It is part of the view, never stored: learning from it stays #140's.
2. `?` (the **open** mark) means seen but not understood well enough to describe. An
   aspect the subject has but the character neither holds nor perceives (the wolf's heart)
   is not shown at all. Until perception can see something it can't explain (#282), no
   element is open.
3. The marks show by colour and by style (bold, italic, strikethrough) and, where a
   frontend can, by effect (a ripple or sparkle). Weight alone isn't enough. The Inspect
   panel carries a one-line legend.
4. Creature glyphs on the map get a colour apart from ground (#279's first half).

## Rationale
In the first slice review, the panel showed `?` for the very fur and scales the character
was looking at, while the scales were what made the snake "a reptile". A `?` for every
unheld aspect also leaked: it sat where "heart" sorts. The owner didn't notice the trust
marks at all in the stills.

## Alternatives

| Option | Reason rejected |
|---|---|
| Seen-now elements as confirmed | Blurs held from seen; the owner wants knowing left to learning |
| Leave the panel to held facts | The snake keeps reading `traits ?` |
| A legend only | The marks still barely show at capture size |

## Consequences
- `abhelm_api::TrustMark` gains `Visible`, and `Open`'s meaning narrows; perception's
  present stage and the glyph inspect panel follow, with golden frames.
- How unexplained anatomy is perceived, and an anatomy pane, are #282's. Where knowledge
  came from (its source) is #281's.
