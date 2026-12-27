// The limits of the receiving side, all in one place (docs/send.md, docs/send-deploy.md). Original code.

export const DAY_MS = 24 * 3600 * 1000;

export const MAX_FILE = 25 * 1024 * 1024; // each file
export const MAX_FORM = 16 * 1024; // the form without the files, in bytes
export const MAX_NOTE = 2000; // characters
export const MAX_CONTACT = 200;

export const SENDER_PER_DAY = 5; // sendings of one sender
export const SENDER_DELETES = 20; // tries to delete of one sender, right or wrong
export const ALL_PER_DAY = 40; // sendings of everybody together
export const BYTES_PER_DAY = 500 * 1024 * 1024;
export const BUCKET = 5 * 1000 ** 3; // half of what R2 gives free each month

export const KEEP_DAYS = 360; // so that all is gone before 12 months, with days to spare
export const UNFINISHED_MS = DAY_MS; // a sending that stopped half way
