## #132 - How much may come in a day, so that there is room for weeks

**Proposed** with the pull request that adds this file. The numbers are the owner's choice. Nothing is live.

| | Before | While more than half of the 5 GB is free | In the reserve, the last 2.5 GB |
|---|---|---|---|
| from one sender in a day | 5 sendings | 5 sendings, 50 MB | 5 sendings, 25 MB |
| from everybody in a day | 40 sendings, 500 MB | 40 sendings, 200 MB | 40 sendings, 100 MB |

"MB" is 1024 x 1024 bytes here, as for the largest file, 25 MB. The 5 GB are 5,000,000,000 bytes.

**Why these.**
- **Each allowed file still fits.** 25 MB is the smallest number in the table. Outside of the reserve a drawing and a STEP file of 25 MB each fit too. In the reserve they do not fit together, and the page says to try it without the STEP file.
- **Room for weeks.** When each day is used up, the bucket lasts 12 days to the reserve and 24 more in it, about 5 weeks; before, it was 10 days. The maintainer fetches each week and sees it in time.
- **One or two senders leave room for others.** Two of them can take half of a day at most, also in the reserve. In a week that is 0.7 GB of the 5.
- **What goes again is given back.** A sending that broke off or was deleted on the same day does not count for the size of the day, so a person can send once more. The number of sendings stays counted.

**Making room** is written in [send.md](../send.md#for-the-maintainer-making-room): by the codes, on the page. For this, and because a person is promised that a code deletes, a right code is always accepted; only wrong ones are counted, 20 a day for one sender. A code has 120 random bits, so nobody finds one by trying.

**Dropped.**
- *Less than 25 MB a day:* would refuse a file that the page allows.
- *Remembering a sender for longer than a day:* would make a fairer share of the whole room, but we promise to keep the hash of an address for about a day only.
- *Keeping drawings for a shorter time:* a fault is often mended months later. It stays open in [the first decision](132-send-a-drawing.md).

**Known gap.** Many senders together can still use up a day, and in some weeks the room. Then the maintainer makes room or [switches it off](../send-deploy.md#switch-it-off).

**Cost to change.** The numbers are in one file, `send/src/limits.js`.
