## #132 - Sending a drawing for testing, private or public

**Proposed** with the pull request for #132. It concerns private data, a cloud service and a promise to people, so the owner decides. Nothing is live.

- **The page that sends is served by the Worker itself.** Labs takes no page that lets scripts or requests go to another host, and the check against robots needs both. So `web/page/send.html` on Labs has no script and says that it is not open; `send/build.mjs` makes the live page from the same file. The main page keeps its policy and its promise that nothing is uploaded.
- **No way to read from outside.** The bucket is private, and the Worker has no code that gives out a file or a list. The maintainer reads with a key for this one bucket that cannot write.
- **The code is the name.** 120 random bits name the folder in the bucket and are the key to delete. The sender's file name is never sent.
- **The kind of a file is known by its first bytes**, after it is stored and before it counts. A wrong one is deleted at once with its form. The fetching side looks again.
- **One counter for all limits**, a Durable Object, because a count in several places can be passed by many sendings at once. It keeps a keyed hash of the address of a sender; key and hash go each day.
- **Deleted three times:** by the Worker after 360 days, by a rule of the bucket after 362, and on the maintainer's computer by the fetching script, which also takes away what is gone from the bucket.
- **Closed is the normal state.** The settings in the repository say closed; only the command that opens it says otherwise. So the plain command switches it off.
- **Languages.** The Worker is plain JavaScript, which Cloudflare runs without a build. The fetching side is Python without packages, as the other scripts here.
- **One package, for tests only:** Miniflare 5 (MIT), Cloudflare's local simulator, fixed by `package-lock.json`. It brings `sharp`, whose picture library libvips is under the LGPL. We do not link, ship or call it; it lies in the test tool, which AGENTS.md allows as an external program in tests.

**Why.** The drawings that fail are the ones we need, and most people will not put them into a public issue.

**Dropped.**
- *Mail or a form service:* a mailbox keeps everything, and a service adds one more company that sees the drawings.
- *The files through a page of ours for the maintainer:* a second door, with a login to guard.
- *Cloudflare's own rate limits for Workers:* counted in each place by itself and only roughly, by their documentation.
- *Drawing the file again to make it harmless:* the faults that we look for are in the original bytes.

**Open, for the owner.**
- AGENTS.md says "Never commit a customer's or user's drawing". Read strictly, a public drawing (CC0) may not go into the repository either. That sentence is not changed here.
- Whether the account is on the Workers Free plan, on which the cost of $0 rests.
- Whether 12 months, 5 GB and 40 sendings a day are right.

**Known gaps.** Nobody checks whether a sender may really share the drawing. A sender with many addresses can use up the 40 places of a day. A file can be a true PDF and still be hostile, which is why it is only read without a network.

**Cost to change.** The limits are one file, `send/src/limits.js`. Another host needs a new `worker.js` and `counter.js`; the page and the format of the fetched folder stay.
