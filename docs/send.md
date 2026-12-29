# Sending a drawing: what we promise

**Not open yet.** This is what will hold once it is.

1. **Private stays private.** A drawing sent as "private" is used only to test pdf2sc. It is never published, and neither is a part or a picture made from it. **A private drawing is never given to an outside AI service.**
2. **Public is CC0.** A drawing sent as "public" may be used by everybody for everything, without asking ([CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/)). Once published, it cannot be called back.
3. **Who sees it:** the maintainer. A public drawing can be seen by everybody, and the AI agents that work on pdf2sc read it too; some of them are cloud AI services. Each drawing is stored at Cloudflare.
4. **How long:** at most 12 months. Then it is deleted from the storage and from the maintainer's computer.
5. **Deleted when you say so:** type the code. The page shows it before the drawing goes up, so you have it whatever happens. The storage forgets the drawing at once, the maintainer's computer at the next fetch. A public drawing that was published, or that an AI service has read, we cannot take back.
6. **No name needed.** The file's name is not sent, and a way to reach you is optional. For the limit of drawings each day we keep a keyed hash of your internet address for about a day. Cloudflare sees the address itself, also for its [check against robots](https://www.cloudflare.com/turnstile-privacy-policy/).
7. **Nobody can fetch it from outside.** There is no download address and no list.
8. **Black out the names** in the title block of a private drawing before you send it. We do not do it for you.
9. **Do not send** a secret of your employer or a customer, anything export controlled, or a drawing of a weapon.
10. **No promise of a repair.** A drawing helps us, but we may not get to it, and we may not answer.
11. **Your note and the way to reach you are only for the maintainer.** They are never published and never given to an AI, also when the drawing is public. They are kept apart from the drawing, and deleted with it.
12. **Only a whole sending counts.** At the end the page confirms that all has arrived. What was never confirmed, because the connection broke or the page was closed, is not used and is deleted in the next night (the night after, when it began less than an hour before).

## For the maintainer: making room

The storage holds 5 GB. Each drawing stays for up to 350 days, so when many come, some have to go earlier. Above 2.5 GB less is taken each day, and at 5 GB nothing ([the numbers](decisions/132-room-for-weeks.md)).

1. [Fetch](send-deploy.md#fetching) first: then the code of each confirmed drawing is in `sent.noindex/only-for-us/<name>.json` on your computer.
2. Choose what goes: first what is no drawing or came twice, then what is mended or tested, the oldest first. `<name>` is also the name of the folder with the drawing.
3. Type its code on the page, in the field to delete, as the sender would. A right code is always accepted, so there is no limit to how many you delete in a day. The room is free at once.
4. Fetch again: the deleted ones go from your computer too.

**Do not delete in the dashboard of Cloudflare.** The service does not see that and goes on counting the room as taken.
