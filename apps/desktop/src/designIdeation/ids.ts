/**
 * Prefixed ULID ids generated synchronously in the UI for capabilities and
 * variants. Kernel-generated design, part and item ids use the same shape
 * (`<prefix>_` + 26-character Crockford Base32 ULID).
 */

import type { IdKind } from "./model";

const CROCKFORD = "0123456789ABCDEFGHJKMNPQRSTVWXYZ";
const MAX_TIME = 2 ** 48 - 1;
const MASK_80 = (1n << 80n) - 1n;

const PREFIX: Record<IdKind, string> = {
  dsn: "dsn_",
  cap: "cap_",
  var: "var_",
  prt: "prt_",
  itm: "itm_",
  sub: "sub_",
  tsk: "tsk_",
  dec: "dec_",
  prb: "prb_",
  lnk: "lnk_",
};

let lastTime = -1;
let lastRandom = 0n;

function randomBytes(length: number): Uint8Array {
  const bytes = new Uint8Array(length);
  const source = globalThis.crypto;
  if (source && typeof source.getRandomValues === "function") {
    source.getRandomValues(bytes);
    return bytes;
  }
  for (let index = 0; index < length; index += 1) {
    bytes[index] = Math.floor(Math.random() * 256);
  }
  return bytes;
}

function random80(): bigint {
  let value = 0n;
  for (const byte of randomBytes(10)) {
    value = (value << 8n) | BigInt(byte);
  }
  return value & MASK_80;
}

function encodeBase32(value: bigint, length: number): string {
  let out = "";
  let rest = value;
  for (let index = 0; index < length; index += 1) {
    out = CROCKFORD[Number(rest & 31n)] + out;
    rest >>= 5n;
  }
  return out;
}

/** A monotonic 26-character Crockford Base32 ULID. */
export function newUlid(now: number = Date.now()): string {
  const timestamp = Math.min(MAX_TIME, Math.max(0, Math.trunc(now)));
  let time = timestamp;
  if (time <= lastTime) {
    time = lastTime;
    lastRandom = (lastRandom + 1n) & MASK_80;
  } else {
    lastTime = time;
    lastRandom = random80();
  }
  return encodeBase32(BigInt(time), 10) + encodeBase32(lastRandom, 16);
}

/** A prefixed ULID: `cap_…`, `var_…`, `prt_…`, `itm_…`, `sub_…`, `tsk_…`, `dec_…`, `prb_…`, `lnk_…` or `dsn_…`. */
export function newPrefixedId(kind: IdKind): string {
  return `${PREFIX[kind]}${newUlid()}`;
}
